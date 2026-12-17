//! Asking the machine server's builder to sync one worktree.
//!
//! Owed no unit test of its own beyond `sync_reply_answer_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs and crates/tessera/tests/validation/server/index_commands.rs
//! run.

use super::control_request::control_request;
use super::sync_reply_answer::sync_reply_answer;
use super::ControlFailure;
use ::builder::SyncAnswer;
use serde_json::json;
use std::path::Path;

pub fn request_project_sync(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<Option<SyncAnswer>, ControlFailure> {
    let mut params = json!({"op": "sync", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let reply = control_request(state_dir, "ccting/indexWrite", "sync", params, print_notices)?;
    if reply["routed"] == true && reply["result"]["building"] == true {
        return Ok(None);
    }
    sync_reply_answer(reply).map(Some)
}
