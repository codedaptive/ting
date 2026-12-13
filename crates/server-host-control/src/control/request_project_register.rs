//! Asking the machine server to register a root over a base through its builder.

use super::control_request_with_progress::control_request;
use super::ControlFailure;
use ::builder::registry::RegisteredProject;
use index_data::ProjectKind;
use serde_json::json;
use std::path::Path;

/// The id of the one request it sends.
const REQUEST_ID: &str = "projectRegister";

/// The failure when the reply's `result` is not a registration record.
const NOT_A_RECORD: &str = "the Ting server's answer is not a registration record";

/// The record the machine server of `state_dir` has its builder write for `root` over `base` as a `kind` layer
/// (`control_request`, which reaches or starts it): one `ccting/projectRegister` request. The builder checks the
/// base. Err is `control_request`'s (a refusal is `Failed` with the builder's message), or `Failed(NOT_A_RECORD)`.
pub fn request_project_register(
    state_dir: &Path,
    root: &Path,
    base: &str,
    kind: ProjectKind,
) -> Result<RegisteredProject, ControlFailure> {
    let params = json!({"root": root, "base": base, "kind": kind});
    let result = control_request(state_dir, "ccting/projectRegister", REQUEST_ID, params, true)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_RECORD.to_string()))
}
