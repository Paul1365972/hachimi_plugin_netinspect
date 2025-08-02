mod hooks;

use anyhow::Result;
use hachimi_plugin_sdk::{api::HachimiApi, hachimi_plugin, sys::InitResult};
use log::{error, info};

static mut API: Option<HachimiApi> = None;

#[hachimi_plugin]
pub fn main(api: HachimiApi) -> InitResult {
    unsafe {
        API = Some(api);
    }
    _ = hachimi_plugin_sdk::log::init(api, log::Level::Debug);

    info!("Hello Hachimi from NetInspect!");

    let result = init(api);
    match result {
        Ok(()) => InitResult::Ok,
        Err(err) => {
            error!("Failed to initialize: {err}");
            InitResult::Error
        }
    }
}

pub fn init(api: HachimiApi) -> Result<()> {
    hooks::init(api)?;
    Ok(())
}
