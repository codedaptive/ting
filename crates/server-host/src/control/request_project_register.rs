//! Asking the machine server to register a root over a base through its builder.

use super::control_request::control_request;
use super::ControlFailure;
use ::builder::registry::{ProjectKind, RegisteredProject};
use serde_json::json;
use std::path::Path;

/// The id of the one request it sends.
const REQUEST_ID: &str = "projectRegister";

/// The failure when the reply's `result` is not a registration record.
const NOT_A_RECORD: &str = "the Ting server's answer is not a registration record";

pub fn request_project_register(
    state_dir: &Path,
    root: &Path,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> Result<RegisteredProject, ControlFailure> {
    let mut params = json!({"root": root, "base": base, "kind": kind});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = control_request(state_dir, "ccting/projectRegister", REQUEST_ID, params, true)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_RECORD.to_string()))
}
