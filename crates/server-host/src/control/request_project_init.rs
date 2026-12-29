use super::building_place::building_place;
use super::control_request_with_progress::control_request_with_progress;
use super::routed_write_result::routed_write_result;
use super::write_guidance::write_guidance;
use super::{ControlFailure, WriteAnswer};
use ::builder::{BuildProgress, InitAnswer};
use serde_json::json;
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

pub fn request_project_init(
    state_dir: &Path,
    faults: &dyn FaultLog,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
    progress: &mut dyn FnMut(BuildProgress),
) -> Result<WriteAnswer<InitAnswer>, String> {
    let mut params = json!({"op": "init", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    control_request_with_progress(state_dir, faults, "ccting/indexWrite", "init", params, print_notices, progress)
        .and_then(|reply| {
            if let Some(guidance) = write_guidance(&reply) {
                return Ok(WriteAnswer::Guidance(guidance));
            }
            if let Some(place) = building_place(&reply) {
                return Ok(WriteAnswer::Building(place));
            }
            serde_json::from_value(routed_write_result(reply, "init")?)
                .map(WriteAnswer::Done)
                .map_err(|_| ControlFailure::Failed("the Ting server's init reply is not an init answer".to_string()))
        })
        .map_err(|failure| match failure {
            ControlFailure::Failed(message) => message,
            ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage => {
                format!("the Ting server answered that {} is not initialized", root.display())
            }
        })
}
