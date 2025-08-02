use crate::hooks::stack_trace;
use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use hachimi_plugin_sdk::il2cpp::ext::Il2CppStringExt;
use hachimi_plugin_sdk::il2cpp::helpers::Array;
use hachimi_plugin_sdk::il2cpp::types::{Il2CppArray, Il2CppString};
use log::info;

static mut CONVERT_FROMBASE64_ORIG: usize = 0;
static mut CONVERT_TOBASE64_ORIG: usize = 0;
static mut GENRANDOMBYTES_ORIG: usize = 0;
static mut HEX2BIN_ORIG: usize = 0;
static mut BIN2HEX_ORIG: usize = 0;

type ConvertFromBase64Fn = extern "C" fn(*mut Il2CppString) -> *mut Il2CppArray;
type ConvertToBase64Fn = extern "C" fn(*mut Il2CppArray) -> *mut Il2CppString;
type GenRandomBytesFn = extern "C" fn(i32) -> *mut Il2CppArray;
type Hex2binFn = extern "C" fn(*mut Il2CppString) -> *mut Il2CppArray;
type Bin2HexFn = extern "C" fn(*mut Il2CppArray) -> *mut Il2CppString;

unsafe extern "C" fn convert_frombase64_hook(input: *mut Il2CppString) -> *mut Il2CppArray {
    let orig_fn: ConvertFromBase64Fn = std::mem::transmute(CONVERT_FROMBASE64_ORIG);

    let result = orig_fn(input);

    let input_str = (*input).as_utf16str().to_string();
    let result_array: Array<u8> = Array::from(result);
    info!(
        "Convert.FromBase64String - ({} Bytes) `{}`",
        result_array.len(),
        input_str
    );
    stack_trace::log_stack_trace("Convert.FromBase64String");

    result
}

unsafe extern "C" fn convert_tobase64_hook(input: *mut Il2CppArray) -> *mut Il2CppString {
    let orig_fn: ConvertToBase64Fn = std::mem::transmute(CONVERT_TOBASE64_ORIG);

    let result = orig_fn(input);

    let input_array: Array<u8> = Array::from(input);
    let result_str = (*result).as_utf16str().to_string();
    info!(
        "Convert.ToBase64String - ({} Bytes) `{}`",
        input_array.len(),
        result_str
    );
    stack_trace::log_stack_trace("Convert.ToBase64String");

    result
}

unsafe extern "C" fn genrandombytes_hook(length: i32) -> *mut Il2CppArray {
    let orig_fn: GenRandomBytesFn = std::mem::transmute(GENRANDOMBYTES_ORIG);

    let result = orig_fn(length);

    let result_array: Array<u8> = Array::from(result);
    info!(
        "GallopUtil.GenRandomBytes - ({} Bytes) {:02x?}",
        length,
        result_array.as_slice()
    );
    stack_trace::log_stack_trace("GallopUtil.GenRandomBytes");

    result
}

unsafe extern "C" fn hex2bin_hook(input: *mut Il2CppString) -> *mut Il2CppArray {
    let orig_fn: Hex2binFn = std::mem::transmute(HEX2BIN_ORIG);

    let result = orig_fn(input);

    let input_str = (*input).as_utf16str().to_string();
    let result_array: Array<u8> = Array::from(result);
    info!(
        "GallopUtil.Hex2bin - ({} Bytes) `{}`",
        result_array.len(),
        input_str
    );
    stack_trace::log_stack_trace("GallopUtil.Hex2bin");

    result
}

unsafe extern "C" fn bin2hex_hook(input: *mut Il2CppArray) -> *mut Il2CppString {
    let orig_fn: Bin2HexFn = std::mem::transmute(BIN2HEX_ORIG);

    let result = orig_fn(input);

    let input_array: Array<u8> = Array::from(input);
    let result_str = (*result).as_utf16str().to_string();
    info!(
        "GallopUtil.Bin2Hex - ({} Bytes) `{}`",
        input_array.len(),
        result_str
    );
    stack_trace::log_stack_trace("GallopUtil.Bin2Hex");

    result
}

fn hook_convert_frombase64(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let convert_class = il2cpp.get_class(mscorlib_image, c"System", c"Convert");
    if convert_class.is_null() {
        bail!("Convert class not found");
    }

    let frombase64_method = il2cpp.get_method_addr(convert_class, c"FromBase64String", 1);
    if frombase64_method == 0 {
        bail!("Convert.FromBase64String method not found");
    }

    let trampoline = interceptor
        .hook(frombase64_method, convert_frombase64_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Convert.FromBase64String hook unsuccessful"))?;

    unsafe {
        CONVERT_FROMBASE64_ORIG = trampoline;
    }
    info!(
        "Convert.FromBase64String hook installed successfully at 0x{:x}",
        frombase64_method
    );

    Ok(())
}

fn hook_convert_tobase64(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let convert_class = il2cpp.get_class(mscorlib_image, c"System", c"Convert");
    if convert_class.is_null() {
        bail!("Convert class not found");
    }

    let tobase64_method = il2cpp.get_method_addr(convert_class, c"ToBase64String", 1);
    if tobase64_method == 0 {
        bail!("Convert.ToBase64String method not found");
    }

    let trampoline = interceptor
        .hook(tobase64_method, convert_tobase64_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Convert.ToBase64String hook unsuccessful"))?;

    unsafe {
        CONVERT_TOBASE64_ORIG = trampoline;
    }
    info!(
        "Convert.ToBase64String hook installed successfully at 0x{:x}",
        tobase64_method
    );

    Ok(())
}

fn hook_genrandombytes(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"GallopUtil");
    if class.is_null() {
        bail!("GallopUtil class not found");
    }

    let method = il2cpp.get_method_addr(class, c"GenRandomBytes", 1);
    if method == 0 {
        bail!("GallopUtil.GenRandomBytes method not found");
    }

    let trampoline = interceptor
        .hook(method, genrandombytes_hook as _)
        .ok_or_else(|| anyhow::anyhow!("GallopUtil.GenRandomBytes hook unsuccessful"))?;

    unsafe {
        GENRANDOMBYTES_ORIG = trampoline;
    }
    info!(
        "GallopUtil.GenRandomBytes hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_hex2bin(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"GallopUtil");
    if class.is_null() {
        bail!("GallopUtil class not found");
    }

    let method = il2cpp.get_method_addr(class, c"Hex2bin", 1);
    if method == 0 {
        bail!("GallopUtil.Hex2bin method not found");
    }

    let trampoline = interceptor
        .hook(method, hex2bin_hook as _)
        .ok_or_else(|| anyhow::anyhow!("GallopUtil.Hex2bin hook unsuccessful"))?;

    unsafe {
        HEX2BIN_ORIG = trampoline;
    }
    info!(
        "GallopUtil.Hex2bin hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_bin2hex(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"GallopUtil");
    if class.is_null() {
        bail!("GallopUtil class not found");
    }

    let method = il2cpp.get_method_addr(class, c"Bin2Hex", 1);
    if method == 0 {
        bail!("GallopUtil.Bin2Hex method not found");
    }

    let trampoline = interceptor
        .hook(method, bin2hex_hook as _)
        .ok_or_else(|| anyhow::anyhow!("GallopUtil.Bin2Hex hook unsuccessful"))?;

    unsafe {
        BIN2HEX_ORIG = trampoline;
    }
    info!(
        "GallopUtil.Bin2Hex hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

pub fn init(api: HachimiApi) -> Result<()> {
    info!("Initializing crypto conversion hooks...");

    hook_convert_frombase64(api)?;
    hook_convert_tobase64(api)?;
    hook_genrandombytes(api)?;
    hook_hex2bin(api)?;
    hook_bin2hex(api)?;

    info!("Crypto conversion hooks initialization completed");
    Ok(())
}
