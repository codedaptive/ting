// codechi:test rit
use super::timeout_evidence::timeout_evidence;
use crate::bounded_child::bounded_child_wait;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, SystemTime};

pub(crate) fn bounded_wait_stderr(
    child: &mut Child,
    command_line: &str,
    folder: &Path,
    state: Option<&Path>,
    since: SystemTime,
    limit: Duration,
) -> (ExitStatus, String) {
    let (status, stderr) = bounded_child_wait(child, command_line, folder, limit, &mut || {
        timeout_evidence(state, since)
    })
    .unwrap_or_else(|evidence| panic!("{evidence}"));
    (status, String::from_utf8_lossy(&stderr).into_owned())
}
