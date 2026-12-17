//! One request on the ccting CLI's control connection to the machine server, handing over the progress reports
//! the server streams before the reply.

use server_host_launch::control::reach_or_start_server;
use super::ControlFailure;
use index_data::IndexProgress;
use server_host_exchange::exchange;
use serde_json::{json, Value};
use std::io::BufReader;
use std::path::Path;

/// The `result` of the request `method` with `params` and `id` on the machine server of `state_dir`, reaching or
/// starting it as every launcher does (`reach_or_start_server`, its notices on stderr when `print_notices`, and
/// nowhere otherwise), each progress report the server sends before the reply handed to `progress` in order
/// (`exchange`). The hello is the CLI's control hello: `control: 1` and no `launchDir` key, so the server
/// makes a control session, and `tools: ""`, so the session has no allowlist whatever the server process's
/// `CCTING_MCP_TOOLS` says. The answer has no timeout. Err: `exchange`'s, or `Failed` with why the server
/// could not be reached or started, or closed early.
pub(super) fn control_request_with_progress(
    state_dir: &Path,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
    progress: &mut dyn FnMut(IndexProgress),
) -> Result<Value, ControlFailure> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = json!({"ccting_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let stream = reach_or_start_server(state_dir, version, &hello.to_string(), print_notices)
        .map_err(|failure| ControlFailure::Failed(failure.to_string()))?;
    exchange(BufReader::new(&stream), &stream, method, id, params, progress)
}

/// The `result` of the request `method` with `params` and `id` on the machine server of `state_dir`:
/// `control_request_with_progress`'s, with any progress report the server sends before the reply dropped. Err:
/// that function's.
pub(super) fn control_request(
    state_dir: &Path,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
) -> Result<Value, ControlFailure> {
    control_request_with_progress(state_dir, method, id, params, print_notices, &mut |_| {})
}
