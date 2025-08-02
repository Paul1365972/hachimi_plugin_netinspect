// mod coroutine;
mod conversion;
mod ids;
mod main_screen;
mod network;
mod stack_trace;
// mod sql;

use anyhow::Result;
use hachimi_plugin_sdk::api::HachimiApi;

pub fn init(api: HachimiApi) -> Result<()> {
    stack_trace::init(api)?;
    main_screen::init(api)?;
    // sql::init(api)?;
    // network1::init(api)?;
    network::init(api)?;
    // conversion::init(api)?;
    ids::init(api)?;
    // coroutine::init(api)?;
    Ok(())
}
