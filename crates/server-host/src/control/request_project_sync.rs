use super::control_request::control_request;
use super::sync_reply_answer::sync_reply_answer;
use super::{ControlFailure, WriteAnswer};
use ::builder::SyncAnswer;
use serde_json::json;
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

pub fn request_project_sync(
    state_dir: &Path,
    faults: &dyn FaultLog,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<WriteAnswer<SyncAnswer>, ControlFailure> {
    let mut params = json!({"op": "sync", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let reply = control_request(state_dir, faults, "ccting/indexWrite", "sync", params, print_notices)?;
    sync_reply_answer(reply)
}
