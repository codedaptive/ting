//! The launcher's answer to "may I start a server now?".

use super::{replace_older_server, OlderServer};
use crate::daemon::ServerPaths;
use std::path::Path;

/// Whether a launcher may start a server for the state dir `state` now: the `replace_older` step
/// `reach_server` asks, with `answered` saying an older server answered the launcher's probe. A state
/// dir that cannot be described holds no server to replace (yes). Otherwise an older server is stopped first
/// (`replace_older_server`); one that stays (not older, not proven, or still shutting down) after it answered
/// this launcher means no, so the launcher never starts a second server beside one that answers. `notice` is
/// the caller's sink for the replace step's lines: stderr for `serve --mcp` and the CLI commands but the prompt
/// hook, silent for `botlink` and the prompt hook.
pub fn may_start_server(state: &Path, version: &str, answered: bool, notice: &dyn Fn(&str)) -> bool {
    ServerPaths::for_state_dir(&crate::daemon::TING, state).is_none_or(|paths| {
        replace_older_server(&paths, version, answered, notice) != OlderServer::Kept || !answered
    })
}
