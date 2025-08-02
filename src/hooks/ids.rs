use crate::hooks::stack_trace;
use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use hachimi_plugin_sdk::il2cpp::ext::Il2CppStringExt;
use hachimi_plugin_sdk::il2cpp::types::Il2CppString;
use log::info;

static mut CERT_GET_UDID_ORIG: usize = 0;
static mut CERT_GET_VIEWERID_ORIG: usize = 0;
static mut CERT_GET_SESSIONID_ORIG: usize = 0;
static mut CERT_SET_UDID_ORIG: usize = 0;
static mut CERT_SET_VIEWERID_ORIG: usize = 0;
static mut CERT_SET_SESSIONID_ORIG: usize = 0;

type CertGetUdidFn = extern "C" fn() -> *mut Il2CppString;
type CertGetViewerIdFn = extern "C" fn() -> i64;
type CertGetSessionIdFn = extern "C" fn() -> *mut Il2CppString;
type CertSetUdidFn = extern "C" fn(*mut Il2CppString);
type CertSetViewerIdFn = extern "C" fn(i64);
type CertSetSessionIdFn = extern "C" fn(*mut Il2CppString);

unsafe extern "C" fn cert_get_udid_hook() -> *mut Il2CppString {
    let orig_fn: CertGetUdidFn = std::mem::transmute(CERT_GET_UDID_ORIG);
    let result = orig_fn();

    if !result.is_null() {
        let udid_str = (*result).as_utf16str().to_string();
        info!("Certification.get_Udid - `{}`", udid_str);
    } else {
        info!("Certification.get_Udid - null");
    }
    stack_trace::log_stack_trace("Certification.get_Udid");

    result
}

unsafe extern "C" fn cert_get_viewerid_hook() -> i64 {
    let orig_fn: CertGetViewerIdFn = std::mem::transmute(CERT_GET_VIEWERID_ORIG);
    let result = orig_fn();

    info!("Certification.get_ViewerId - {}", result);
    stack_trace::log_stack_trace("Certification.get_ViewerId");

    result
}

unsafe extern "C" fn cert_get_sessionid_hook() -> *mut Il2CppString {
    let orig_fn: CertGetSessionIdFn = std::mem::transmute(CERT_GET_SESSIONID_ORIG);
    let result = orig_fn();

    if !result.is_null() {
        let session_str = (*result).as_utf16str().to_string();
        info!("Certification.get_SessionId - `{}`", session_str);
    } else {
        info!("Certification.get_SessionId - null");
    }
    stack_trace::log_stack_trace("Certification.get_SessionId");

    result
}

unsafe extern "C" fn cert_set_udid_hook(value: *mut Il2CppString) {
    let orig_fn: CertSetUdidFn = std::mem::transmute(CERT_SET_UDID_ORIG);

    if !value.is_null() {
        let udid_str = (*value).as_utf16str().to_string();
        info!("Certification.set_Udid - `{}`", udid_str);
    } else {
        info!("Certification.set_Udid - null");
    }
    stack_trace::log_stack_trace("Certification.set_Udid");

    orig_fn(value);
}

unsafe extern "C" fn cert_set_viewerid_hook(value: i64) {
    let orig_fn: CertSetViewerIdFn = std::mem::transmute(CERT_SET_VIEWERID_ORIG);

    info!("Certification.set_ViewerId - {}", value);
    stack_trace::log_stack_trace("Certification.set_ViewerId");

    orig_fn(value);
}

unsafe extern "C" fn cert_set_sessionid_hook(value: *mut Il2CppString) {
    let orig_fn: CertSetSessionIdFn = std::mem::transmute(CERT_SET_SESSIONID_ORIG);

    if !value.is_null() {
        let session_str = (*value).as_utf16str().to_string();
        info!("Certification.set_SessionId - `{}`", session_str);
    } else {
        info!("Certification.set_SessionId - null");
    }
    stack_trace::log_stack_trace("Certification.set_SessionId");

    orig_fn(value);
}

fn hook_cert_get_udid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"get_Udid", 0);
    if method == 0 {
        bail!("Certification.get_Udid method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_get_udid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.get_Udid hook unsuccessful"))?;

    unsafe {
        CERT_GET_UDID_ORIG = trampoline;
    }
    info!(
        "Certification.get_Udid hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_cert_get_viewerid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"get_ViewerId", 0);
    if method == 0 {
        bail!("Certification.get_ViewerId method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_get_viewerid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.get_ViewerId hook unsuccessful"))?;

    unsafe {
        CERT_GET_VIEWERID_ORIG = trampoline;
    }
    info!(
        "Certification.get_ViewerId hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_cert_get_sessionid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"get_SessionId", 0);
    if method == 0 {
        bail!("Certification.get_SessionId method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_get_sessionid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.get_SessionId hook unsuccessful"))?;

    unsafe {
        CERT_GET_SESSIONID_ORIG = trampoline;
    }
    info!(
        "Certification.get_SessionId hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_cert_set_udid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"set_Udid", 1);
    if method == 0 {
        bail!("Certification.set_Udid method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_set_udid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.set_Udid hook unsuccessful"))?;

    unsafe {
        CERT_SET_UDID_ORIG = trampoline;
    }
    info!(
        "Certification.set_Udid hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_cert_set_viewerid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"set_ViewerId", 1);
    if method == 0 {
        bail!("Certification.set_ViewerId method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_set_viewerid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.set_ViewerId hook unsuccessful"))?;

    unsafe {
        CERT_SET_VIEWERID_ORIG = trampoline;
    }
    info!(
        "Certification.set_ViewerId hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

fn hook_cert_set_sessionid(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("umamusume.dll image is null");
    }

    let class = il2cpp.get_class(image, c"Gallop", c"Certification");
    if class.is_null() {
        bail!("Certification class not found");
    }

    let method = il2cpp.get_method_addr(class, c"set_SessionId", 1);
    if method == 0 {
        bail!("Certification.set_SessionId method not found");
    }

    let trampoline = interceptor
        .hook(method, cert_set_sessionid_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Certification.set_SessionId hook unsuccessful"))?;

    unsafe {
        CERT_SET_SESSIONID_ORIG = trampoline;
    }
    info!(
        "Certification.set_SessionId hook installed successfully at 0x{:x}",
        method
    );

    Ok(())
}

pub fn init(api: HachimiApi) -> Result<()> {
    info!("Initializing Certification ID hooks...");

    hook_cert_get_udid(api)?;
    hook_cert_get_viewerid(api)?;
    hook_cert_get_sessionid(api)?;
    hook_cert_set_udid(api)?;
    hook_cert_set_viewerid(api)?;
    hook_cert_set_sessionid(api)?;

    info!("Starting Certification monitor thread...");
    // start_certification_monitor();

    info!("Certification ID hooks initialization completed");
    Ok(())
}
