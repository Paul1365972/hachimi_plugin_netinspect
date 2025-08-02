use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use log::info;

static mut PUSH_DIALOG_ORIG: usize = 0;
type PushDialogFn = extern "C" fn();

unsafe extern "C" fn push_dialog_hook() {
    let orig_fn: PushDialogFn = unsafe { std::mem::transmute(PUSH_DIALOG_ORIG) };
    info!("Title screen menu opened");
    orig_fn();
}

pub fn init(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"umamusume.dll");
    if image.is_null() {
        bail!("Image is null")
    }

    let class = il2cpp.get_class(image, c"Gallop", c"DialogTitleMenu");
    if class.is_null() {
        bail!("Class is null")
    }

    let push_dialog = il2cpp.get_method_addr(class, c"PushDialog", 0);
    if push_dialog == 0 {
        bail!("PushDialog is null")
    }

    let Some(trampoline) = interceptor.hook(push_dialog, push_dialog_hook as _) else {
        bail!("Hook unsuccessful")
    };
    unsafe {
        PUSH_DIALOG_ORIG = trampoline;
    }

    info!("Main Screen hook added successfully");
    Ok(())
}
