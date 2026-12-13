//! Asking the machine server's builder to remove one root's data folder.

use super::control_request_with_progress::control_request;
use server_host_exchange::routed_write_result;
use super::ControlFailure;
use serde_json::{json, Value};
use std::path::Path;

/// Whether the builder removed `root`'s data folder `folder` (the CLI's raw `CCTING_DIR`, the key left out when
/// None), from the machine server of `state_dir` (`control_request`, which reaches or starts it, its notices on
/// stderr when `print_notices`): one `ccting/indexWrite` `{op: "uninit", root, folder}` request. Err is the
/// sentence the command prints: a `Failed` message of `control_request` (the builder's refusal, such as a rebuild in
/// progress or a held writer lock, and nothing was deleted) or of `routed_write_result`, or that the routed result
/// has no `removed` flag. The server answers an uninit write with no `NOT_INITIALIZED` error, so its
/// `NotInitialized` becomes a plain sentence too and callers have no not-initialized case to handle.
pub fn request_project_uninit(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<bool, String> {
    let mut params = json!({"op": "uninit", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    control_request(state_dir, "ccting/indexWrite", "uninit", params, print_notices)
        .and_then(|reply| routed_write_result(reply, "uninit"))
        .and_then(|result| result.get("removed").and_then(Value::as_bool)
            .ok_or_else(|| ControlFailure::Failed("the Ting server's uninit reply is not a removal answer".to_string())))
        .map_err(|failure| match failure {
            ControlFailure::Failed(message) => message,
            ControlFailure::NotInitialized => format!("the Ting server answered that {} is not initialized", root.display()),
        })
}
