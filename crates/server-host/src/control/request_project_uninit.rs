use super::building_place::building_place;
use super::control_request::control_request;
use super::routed_write_result::routed_write_result;
use super::{ControlFailure, WriteAnswer};
use serde_json::{json, Value};
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

pub fn request_project_uninit(
    state_dir: &Path,
    faults: &dyn FaultLog,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<WriteAnswer<bool>, String> {
    let mut params = json!({"op": "uninit", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    control_request(state_dir, faults, "ccting/indexWrite", "uninit", params, print_notices)
        .and_then(|reply| {
            if let Some(place) = building_place(&reply) {
                return Ok(WriteAnswer::Building(place));
            }
            routed_write_result(reply, "uninit")?
                .get("removed")
                .and_then(Value::as_bool)
                .map(WriteAnswer::Done)
                .ok_or_else(|| ControlFailure::Failed("the Ting server's uninit reply is not a removal answer".to_string()))
        })
        .map_err(|failure| match failure {
            ControlFailure::Failed(message) => message,
            ControlFailure::NotInitialized => format!("the Ting server answered that {} is not initialized", root.display()),
        })
}
