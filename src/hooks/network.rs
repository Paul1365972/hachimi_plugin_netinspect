use anyhow::{bail, Result};
use base64::prelude::*;
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use hachimi_plugin_sdk::il2cpp::helpers::Array;
use hachimi_plugin_sdk::il2cpp::types::{Il2CppArray, Il2CppObject};
use log::{info, warn};
use serde_json::json;
use std::fs;
use std::sync::{LazyLock, Mutex};

static mut COMPRESS_REQUEST_ORIG: usize = 0;
static mut DECOMPRESS_RESPONSE_ORIG: usize = 0;
static mut RIJNDAEL_CREATEDECRYPTOR_ORIG: usize = 0;
static mut RIJNDAEL_CREATEENCRYPTOR_ORIG: usize = 0;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        next_id: 1,
        pending: None,
    })
});

struct State {
    next_id: usize,
    pending: Option<Pending>,
}

#[derive(Default)]
struct Pending {
    id: usize,
    req_compressed: Vec<u8>,
    req_uncompressed: Vec<u8>,
    req_iv: Vec<u8>,
    req_key: Vec<u8>,
    res_compressed: Vec<u8>,
    res_uncompressed: Vec<u8>,
    res_iv: Vec<u8>,
    res_key: Vec<u8>,
}

type CompressRequestFn = extern "C" fn(*mut Il2CppArray) -> *mut Il2CppArray;
type DecompressResponseFn = extern "C" fn(*mut Il2CppArray) -> *mut Il2CppArray;
type RijndaelCreateDecryptorFn =
    extern "C" fn(*mut Il2CppObject, *mut Il2CppArray, *mut Il2CppArray) -> *mut Il2CppObject;
type RijndaelCreateEncryptorFn =
    extern "C" fn(*mut Il2CppObject, *mut Il2CppArray, *mut Il2CppArray) -> *mut Il2CppObject;

fn write_data(filename: &str, data: &serde_json::Value) {
    if let Err(e) = fs::create_dir_all("./network_data/") {
        info!("Failed to create network_data directory: {}", e);
        return;
    }

    let json_str = serde_json::to_string_pretty(data).unwrap_or_default();
    match fs::write(format!("./network_data/{filename}"), json_str) {
        Ok(()) => info!("Wrote network data to {}", filename),
        Err(e) => info!("Failed to write file {}: {}", filename, e),
    }
}

unsafe extern "C" fn compress_request_hook(data: *mut Il2CppArray) -> *mut Il2CppArray {
    let orig_fn: CompressRequestFn = std::mem::transmute(COMPRESS_REQUEST_ORIG);

    let data_array = Array::from(data);
    let uncompressed_data = data_array.as_slice().to_vec();
    {
        let mut state = STATE.lock().unwrap();
        state.pending = Some(Pending {
            id: state.next_id,
            req_uncompressed: uncompressed_data,
            ..Default::default()
        });
        state.next_id += 1;
    }

    warn!("Before compress");
    let result = orig_fn(data);
    warn!("After compress");

    let result_array = Array::from(result);
    let compressed_data = result_array.as_slice().to_vec();
    {
        let mut state = STATE.lock().unwrap();
        state.pending.as_mut().unwrap().req_compressed = compressed_data;
    }

    result
}

unsafe extern "C" fn decompress_response_hook(data: *mut Il2CppArray) -> *mut Il2CppArray {
    let orig_fn: DecompressResponseFn = std::mem::transmute(DECOMPRESS_RESPONSE_ORIG);

    let data_array = Array::from(data);
    let compressed_data = data_array.as_slice().to_vec();
    {
        let mut state = STATE.lock().unwrap();
        state.pending.as_mut().unwrap().res_compressed = compressed_data;
    }

    let result = orig_fn(data);

    let result_array = Array::from(result);
    let uncompressed_data = result_array.as_slice().to_vec();
    {
        let mut state = STATE.lock().unwrap();
        state.pending.as_mut().unwrap().res_uncompressed = uncompressed_data;
    }

    {
        let mut state = STATE.lock().unwrap();
        let pending = state.pending.take().unwrap();

        let json_data = json!({
           "id": pending.id,
           "req_uncompressed": BASE64_STANDARD.encode(&pending.req_uncompressed),
           "req_compressed": String::from_utf8_lossy(&pending.req_compressed),
           "req_key": BASE64_STANDARD.encode(&pending.req_key),
           "req_iv": BASE64_STANDARD.encode(&pending.req_iv),
           "res_uncompressed": BASE64_STANDARD.encode(&pending.res_uncompressed),
           "res_compressed": String::from_utf8_lossy(&pending.res_compressed),
           "res_key": BASE64_STANDARD.encode(&pending.res_key),
           "res_iv": BASE64_STANDARD.encode(&pending.res_iv),
        });

        let filename = format!("{:02}.json", pending.id);
        write_data(&filename, &json_data);
    }

    result
}

unsafe extern "C" fn rijndael_createdecryptor_hook(
    this: *mut Il2CppObject,
    key: *mut Il2CppArray,
    iv: *mut Il2CppArray,
) -> *mut Il2CppObject {
    let orig_fn: RijndaelCreateDecryptorFn = std::mem::transmute(RIJNDAEL_CREATEDECRYPTOR_ORIG);

    let result = orig_fn(this, key, iv);

    let key_array = Array::from(key);
    let iv_array = Array::from(iv);

    let mut state = STATE.lock().unwrap();
    state.pending.as_mut().unwrap().res_key = key_array.as_slice().to_vec();
    state.pending.as_mut().unwrap().res_iv = iv_array.as_slice().to_vec();

    warn!(
        "Found key/iv: `{}` `{}`",
        String::from_utf8_lossy(key_array.as_slice()),
        String::from_utf8_lossy(iv_array.as_slice())
    );

    result
}

unsafe extern "C" fn rijndael_createencryptor_hook(
    this: *mut Il2CppObject,
    key: *mut Il2CppArray,
    iv: *mut Il2CppArray,
) -> *mut Il2CppObject {
    let orig_fn: RijndaelCreateEncryptorFn = std::mem::transmute(RIJNDAEL_CREATEENCRYPTOR_ORIG);

    let result = orig_fn(this, key, iv);

    let key_array = Array::from(key);
    let iv_array = Array::from(iv);

    let mut state = STATE.lock().unwrap();
    state.pending.as_mut().unwrap().req_key = key_array.as_slice().to_vec();
    state.pending.as_mut().unwrap().req_iv = iv_array.as_slice().to_vec();

    result
}

fn hook_compress_request(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("Assembly-CSharp image is null")
    };

    let class = il2cpp.get_class(image, c"Gallop", c"HttpHelper");
    if class.is_null() {
        bail!("HttpHelper class not found")
    };

    let method = il2cpp.get_method_addr(class, c"CompressRequest", 1);
    if method == 0 {
        bail!("HttpHelper.CompressRequest method not found")
    };

    let trampoline = interceptor
        .hook(method, compress_request_hook as _)
        .ok_or_else(|| anyhow::anyhow!("HttpHelper.CompressRequest hook unsuccessful"))?;

    unsafe {
        COMPRESS_REQUEST_ORIG = trampoline;
    }
    info!(
        "HttpHelper.CompressRequest hook installed successfully at 0x{:x}",
        method
    );
    Ok(())
}

fn hook_decompress_response(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("Assembly-CSharp image is null")
    };

    let class = il2cpp.get_class(image, c"Gallop", c"HttpHelper");
    if class.is_null() {
        bail!("HttpHelper class not found")
    };

    let method = il2cpp.get_method_addr(class, c"DecompressResponse", 1);
    if method == 0 {
        bail!("HttpHelper.DecompressResponse method not found")
    };

    let trampoline = interceptor
        .hook(method, decompress_response_hook as _)
        .ok_or_else(|| anyhow::anyhow!("HttpHelper.DecompressResponse hook unsuccessful"))?;

    unsafe {
        DECOMPRESS_RESPONSE_ORIG = trampoline;
    }
    info!(
        "HttpHelper.DecompressResponse hook installed successfully at 0x{:x}",
        method
    );
    Ok(())
}

fn hook_rijndael_createdecryptor(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let rijndael_class = il2cpp.get_class(
        mscorlib_image,
        c"System.Security.Cryptography",
        c"RijndaelManaged",
    );
    if rijndael_class.is_null() {
        bail!("RijndaelManaged class not found");
    }

    let createdecryptor_method = il2cpp.get_method_addr(rijndael_class, c"CreateDecryptor", 2);
    if createdecryptor_method == 0 {
        bail!("RijndaelManaged.CreateDecryptor method not found");
    }

    let trampoline = interceptor
        .hook(createdecryptor_method, rijndael_createdecryptor_hook as _)
        .ok_or_else(|| anyhow::anyhow!("RijndaelManaged.CreateDecryptor hook unsuccessful"))?;

    unsafe {
        RIJNDAEL_CREATEDECRYPTOR_ORIG = trampoline;
    }
    info!(
        "RijndaelManaged.CreateDecryptor hook installed successfully at 0x{:x}",
        createdecryptor_method
    );
    Ok(())
}

fn hook_rijndael_createencryptor(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let rijndael_class = il2cpp.get_class(
        mscorlib_image,
        c"System.Security.Cryptography",
        c"RijndaelManaged",
    );
    if rijndael_class.is_null() {
        bail!("RijndaelManaged class not found");
    }

    let createencryptor_method = il2cpp.get_method_addr(rijndael_class, c"CreateEncryptor", 2);
    if createencryptor_method == 0 {
        bail!("RijndaelManaged.CreateEncryptor method not found");
    }

    let trampoline = interceptor
        .hook(createencryptor_method, rijndael_createencryptor_hook as _)
        .ok_or_else(|| anyhow::anyhow!("RijndaelManaged.CreateEncryptor hook unsuccessful"))?;

    unsafe {
        RIJNDAEL_CREATEENCRYPTOR_ORIG = trampoline;
    }
    info!(
        "RijndaelManaged.CreateEncryptor hook installed successfully at 0x{:x}",
        createencryptor_method
    );
    Ok(())
}

pub fn init(api: HachimiApi) -> Result<()> {
    info!("Initializing HttpHelper hooks...");

    hook_compress_request(api)?;
    hook_decompress_response(api)?;
    hook_rijndael_createdecryptor(api)?;
    hook_rijndael_createencryptor(api)?;

    info!("HttpHelper hooks initialization completed");
    Ok(())
}
