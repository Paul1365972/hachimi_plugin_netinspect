use anyhow::{bail, Result};
use hachimi_plugin_sdk::api::{Hachimi, HachimiApi};
use log::info;

static mut SQL_QUERY_ORIG: usize = 0;
type SqlQueryFn = extern "C" fn(*const std::ffi::c_char) -> *const std::ffi::c_char;

unsafe extern "C" fn sql_query_hook(query: *const std::ffi::c_char) -> *const std::ffi::c_char {
    let orig_fn: SqlQueryFn = unsafe { std::mem::transmute(SQL_QUERY_ORIG) };

    if !query.is_null() {
        let query_str = unsafe { std::ffi::CStr::from_ptr(query) };
        if let Ok(query_utf8) = query_str.to_str() {
            info!("SQL Query: {}", query_utf8);
        }
    }

    orig_fn(query)
}

pub fn init(api: HachimiApi) -> Result<()> {
    let hachimi = Hachimi::instance(&api);
    let il2cpp = api.il2cpp();
    let interceptor = hachimi.interceptor();

    let image = il2cpp.get_assembly_image(c"LibNative.Runtime.dll");
    if image.is_null() {
        bail!("LibNative.Runtime.dll image is null")
    }

    let class = il2cpp.get_class(image, c"LibNative.Sqlite3", c"Query");
    if class.is_null() {
        bail!("LibNative.Sqlite3 class is null")
    }

    let query_method = il2cpp.get_method_addr(class, c"GetText", 1);
    if query_method == 0 {
        bail!("Query method is null")
    }

    let Some(trampoline) = interceptor.hook(query_method, sql_query_hook as _) else {
        bail!("SQL hook unsuccessful")
    };
    unsafe {
        SQL_QUERY_ORIG = trampoline;
    }

    info!("SQL Query hook installed successfully");
    Ok(())
}
