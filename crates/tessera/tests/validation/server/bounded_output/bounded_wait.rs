// codechi:test rit
use super::bounded_wait_stderr;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, SystemTime};

pub(crate) fn bounded_wait(
    child: &mut Child,
    command_line: &str,
    folder: &Path,
    state: Option<&Path>,
    since: SystemTime,
    limit: Duration,
) -> ExitStatus {
    bounded_wait_stderr(child, command_line, folder, state, since, limit).0
}
