use super::{replace_older_server, OlderServer};
use crate::daemon::ServerPaths;
use std::path::Path;
use std::time::Duration;

pub fn may_start_server(
    state: &Path,
    version: &str,
    answered: bool,
    remaining: Duration,
    notice: &dyn Fn(&str),
) -> bool {
    ServerPaths::for_state_dir(state).is_none_or(|paths| {
        replace_older_server(&paths, version, answered, remaining, notice) != OlderServer::Kept || !answered
    })
}
