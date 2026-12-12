use super::may_start_server;
use crate::local_ipc::LocalStream;
use crate::proxy::{reach_server, spawn_detached_server, ReachFailure};
use std::path::Path;
use std::time::Duration;

const REACH_BUDGET: Duration = Duration::from_secs(30);

pub fn reach_or_start_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    print_notices: bool,
) -> Result<LocalStream, ReachFailure> {
    let notice = move |line: &str| {
        if print_notices {
            eprintln!("{line}");
        }
    };
    let state = state_dir.to_owned();
    let ours = version.to_owned();
    let replace = move |answered, remaining| may_start_server(&state, &ours, answered, remaining, &notice);
    reach_server(state_dir, version, hello_line, replace, spawn_detached_server, REACH_BUDGET)
}
