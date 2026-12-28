// codechi:test rit
use super::timeout_evidence::timeout_evidence;
use crate::bounded_child::bounded_run;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

pub(crate) fn try_bounded_output(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
) -> Result<Output, String> {
    let state = command
        .get_envs()
        .find(|(key, _)| *key == "CCTING_STATE_DIR")
        .and_then(|(_, value)| value.map(PathBuf::from));
    let since = SystemTime::now();
    bounded_run(command, input, limit, &mut || {
        timeout_evidence(state.as_deref(), since)
    })
}
