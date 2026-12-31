use super::control_request::control_request;
use super::ControlFailure;
use ::host_lock::fault_log::FaultLog;
use serde_json::json;
use std::path::Path;

const REQUEST_ID: &str = "projectRegister";
const NOT_AN_ANSWER: &str = "the Ting server's answer is not a registration answer";

pub fn request_project_register(state_dir: &Path, faults: &dyn FaultLog) -> Result<String, ControlFailure> {
    let result = control_request(state_dir, faults, "ccting/projectRegister", REQUEST_ID, json!({}), true)?;
    result["message"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
