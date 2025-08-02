use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::HachimiApi;
use hachimi_plugin_sdk::il2cpp::ext::Il2CppStringExt;
use log::warn;

static mut GET_STACK_TRACE_FN: usize = 0;

type GetStackTraceFn = extern "C" fn() -> *mut hachimi_plugin_sdk::il2cpp::types::Il2CppString;

pub fn init(api: HachimiApi) -> Result<()> {
    let il2cpp = api.il2cpp();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let environment_class = il2cpp.get_class(mscorlib_image, c"System", c"Environment");
    if environment_class.is_null() {
        bail!("Environment class not found");
    }

    let get_stack_trace_method = il2cpp.get_method_addr(environment_class, c"get_StackTrace", 0);
    if get_stack_trace_method == 0 {
        bail!("get_StackTrace method not found");
    }

    unsafe {
        GET_STACK_TRACE_FN = get_stack_trace_method;
    }

    Ok(())
}

pub fn log_stack_trace(context: &str) {
    unsafe {
        if GET_STACK_TRACE_FN == 0 {
            warn!("Stack trace uninitialized for context: {}", context);
            return;
        }

        let stack_trace_fn: GetStackTraceFn = std::mem::transmute(GET_STACK_TRACE_FN);
        let stack_trace_ptr = stack_trace_fn();

        if !stack_trace_ptr.is_null() {
            let stack_trace_str = (*stack_trace_ptr).as_utf16str().to_string();
            let stack_trace_str = stack_trace_str.replace("\r", "");
            warn!("Stack trace for {}: {}", context, stack_trace_str);
        } else {
            warn!("Failed to get stack trace for context: {}", context);
        }
    }
}
