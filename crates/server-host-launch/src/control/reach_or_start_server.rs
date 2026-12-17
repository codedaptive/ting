//! Reaching the machine server, or starting it, as every launcher does.

use super::may_start_server;
use crate::local_ipc::LocalStream;
use crate::proxy::reach_server;
use ccsrv_relay::spawn_detached_server;
use ccsrv_relay::ReachFailure;
use std::path::Path;

/// A connection to the server of `state_dir`, of exactly `version`, with `hello_line` sent, found or started
/// as every launcher finds or starts it: `reach_server`, whose replace step is `may_start_server` (an older
/// server is stopped first) and whose start is `spawn_detached_server`. The replace step's notice lines go to
/// stderr when `print_notices` (`serve --mcp` and the CLI commands but the prompt hook), and nowhere otherwise
/// (`botlink` and the prompt hook, whose output other programs read). Err: why the server could not be reached or
/// started.
pub fn reach_or_start_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    print_notices: bool,
) -> Result<LocalStream, ReachFailure> {
    let notice = |line: &str| {
        if print_notices {
            eprintln!("{line}");
        }
    };
    let replace = |answered: bool| may_start_server(state_dir, version, answered, &notice);
    reach_server(state_dir, version, hello_line, &replace, &|paths| {
        spawn_detached_server(&crate::daemon::TING, paths, &["serve", "--mcp"])
    })
}
