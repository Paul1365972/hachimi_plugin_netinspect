use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use hachimi_plugin_sdk::il2cpp::helpers::IEnumerator;
use hachimi_plugin_sdk::il2cpp::types::{
    Il2CppObject, Il2CppString, Il2CppTypeEnum_IL2CPP_TYPE_CLASS,
    Il2CppTypeEnum_IL2CPP_TYPE_OBJECT, Il2CppTypeEnum_IL2CPP_TYPE_STRING,
};
use log::info;

use crate::hooks::stack_trace;

static mut START_COROUTINE_ORIG: usize = 0;
static mut START_COROUTINE_STRING_ORIG: usize = 0;
static mut TASK_RUN_ORIG: usize = 0;

type StartCoroutineIEnumeratorFn =
    extern "C" fn(*mut Il2CppObject, *mut IEnumerator) -> *mut Il2CppObject;
type StartCoroutineStringFn =
    extern "C" fn(*mut Il2CppObject, *mut Il2CppString, *mut Il2CppObject) -> *mut Il2CppObject;
type TaskRunFn = extern "C" fn(*mut Il2CppObject) -> *mut Il2CppObject;

unsafe extern "C" fn start_coroutine_ienumerator_hook(
    this: *mut Il2CppObject,
    routine: *mut IEnumerator,
) -> *mut Il2CppObject {
    let orig_fn: StartCoroutineIEnumeratorFn = std::mem::transmute(START_COROUTINE_ORIG);

    info!("MonoBehaviour.StartCoroutine(IEnumerator) called");
    stack_trace::log_stack_trace("MonoBehaviour.StartCoroutine(IEnumerator)");

    orig_fn(this, routine)
}

unsafe extern "C" fn start_coroutine_string_hook(
    this: *mut Il2CppObject,
    method_name: *mut Il2CppString,
    value: *mut Il2CppObject,
) -> *mut Il2CppObject {
    let orig_fn: StartCoroutineStringFn = std::mem::transmute(START_COROUTINE_STRING_ORIG);

    info!("MonoBehaviour.StartCoroutine(string, object) called");
    stack_trace::log_stack_trace("MonoBehaviour.StartCoroutine(string)");

    orig_fn(this, method_name, value)
}

unsafe extern "C" fn task_run_hook(this: *mut Il2CppObject) -> *mut Il2CppObject {
    let orig_fn: TaskRunFn = std::mem::transmute(TASK_RUN_ORIG);

    info!("Task.Run called");
    stack_trace::log_stack_trace("Task.Run");

    orig_fn(this)
}

fn hook_start_coroutine_enumerator(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let unityengine_image = il2cpp.get_assembly_image(c"UnityEngine.CoreModule.dll");
    if unityengine_image.is_null() {
        bail!("UnityEngine.CoreModule image is null");
    }

    let monobehaviour_class = il2cpp.get_class(unityengine_image, c"UnityEngine", c"MonoBehaviour");
    if monobehaviour_class.is_null() {
        bail!("MonoBehaviour class not found");
    }

    let ienumerator_params = &[Il2CppTypeEnum_IL2CPP_TYPE_CLASS];
    let start_coroutine_method =
        il2cpp.get_method_overload_addr(monobehaviour_class, c"StartCoroutine", ienumerator_params);
    if start_coroutine_method == 0 {
        bail!("MonoBehaviour.StartCoroutine(IEnumerator) method not found");
    }

    let trampoline = interceptor
        .hook(
            start_coroutine_method,
            start_coroutine_ienumerator_hook as _,
        )
        .ok_or_else(|| {
            anyhow::anyhow!("MonoBehaviour.StartCoroutine(IEnumerator) hook unsuccessful")
        })?;

    unsafe {
        START_COROUTINE_ORIG = trampoline;
    }
    info!("MonoBehaviour.StartCoroutine(IEnumerator) hook installed successfully");
    Ok(())
}

fn hook_start_coroutine_string(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let unityengine_image = il2cpp.get_assembly_image(c"UnityEngine.CoreModule.dll");
    if unityengine_image.is_null() {
        bail!("UnityEngine.CoreModule image is null");
    }

    let monobehaviour_class = il2cpp.get_class(unityengine_image, c"UnityEngine", c"MonoBehaviour");
    if monobehaviour_class.is_null() {
        bail!("MonoBehaviour class not found");
    }

    let string_object_params = &[
        Il2CppTypeEnum_IL2CPP_TYPE_STRING,
        Il2CppTypeEnum_IL2CPP_TYPE_OBJECT,
    ];
    let start_coroutine_method = il2cpp.get_method_overload_addr(
        monobehaviour_class,
        c"StartCoroutine",
        string_object_params,
    );
    if start_coroutine_method == 0 {
        bail!("MonoBehaviour.StartCoroutine(string, object) method not found");
    }

    let trampoline = interceptor
        .hook(start_coroutine_method, start_coroutine_string_hook as _)
        .ok_or_else(|| {
            anyhow::anyhow!("MonoBehaviour.StartCoroutine(string, object) hook unsuccessful")
        })?;

    unsafe {
        START_COROUTINE_STRING_ORIG = trampoline;
    }
    info!("MonoBehaviour.StartCoroutine(string, object) hook installed successfully");
    Ok(())
}

fn hook_task_run(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let mscorlib_image = il2cpp.get_assembly_image(c"mscorlib.dll");
    if mscorlib_image.is_null() {
        bail!("mscorlib image is null");
    }

    let task_class = il2cpp.get_class(mscorlib_image, c"System.Threading.Tasks", c"Task");
    if task_class.is_null() {
        bail!("Task class not found");
    }

    let task_run_method = il2cpp.get_method_addr(task_class, c"Run", 1);
    if task_run_method == 0 {
        bail!("Task.Run method not found");
    }

    let trampoline = interceptor
        .hook(task_run_method, task_run_hook as _)
        .ok_or_else(|| anyhow::anyhow!("Task.Run hook unsuccessful"))?;

    unsafe {
        TASK_RUN_ORIG = trampoline;
    }
    info!("Task.Run hook installed successfully");
    Ok(())
}

pub fn init(api: HachimiApi) -> Result<()> {
    info!("Initializing coroutine spawn hooks...");

    if let Err(e) = hook_start_coroutine_enumerator(api) {
        info!("Failed to hook StartCoroutine(IEnumerator): {}", e);
    }

    if let Err(e) = hook_start_coroutine_string(api) {
        info!("Failed to hook StartCoroutine(string, object): {}", e);
    }

    if let Err(e) = hook_task_run(api) {
        info!("Failed to hook Task.Run: {}", e);
    }

    info!("Coroutine spawn hooks initialization completed");
    Ok(())
}
