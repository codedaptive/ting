//! Asking the machine server's builder to sync one worktree.

use super::control_request_with_progress::control_request;
use server_host_exchange::sync_reply_answer;
use super::ControlFailure;
use index_data::SyncResult;
use serde_json::json;
use std::path::Path;

/// The builder's `SyncResult` for `root` in its data folder `folder` (the CLI's raw `CCTING_DIR`, the key left
/// out when None) from the machine server of `state_dir` (`control_request`, which reaches or starts it, its notices
/// on stderr when `print_notices`): one `ccting/indexWrite` `{op: "sync", root, folder}` request; the sync itself
/// has no timeout. Err is `control_request`'s (the server's error message, such as a held writer lock, is
/// `Failed`), or `sync_reply_answer`'s for the reply's result.
pub fn request_project_sync(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<SyncResult, ControlFailure> {
    let mut params = json!({"op": "sync", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    sync_reply_answer(control_request(state_dir, "ccting/indexWrite", "sync", params, print_notices)?)
}
