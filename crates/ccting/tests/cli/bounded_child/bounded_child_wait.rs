// codechi:test rit
use super::run::Run;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::Duration;

pub(crate) fn bounded_child_wait(
    child: &mut Child,
    command_line: &str,
    folder: &Path,
    limit: Duration,
    on_timeout: &mut dyn FnMut() -> String,
) -> Result<(ExitStatus, Vec<u8>), String> {
    let output = Run::new(Some(folder), false).wait(child, command_line, None, limit, on_timeout)?;
    Ok((output.status, output.stderr))
}
