// codechi:test rit
use super::run::Run;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

pub(crate) fn bounded_run(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
    on_timeout: &mut dyn FnMut() -> String,
) -> Result<Output, String> {
    let line = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    let run = Run::new(command.get_current_dir(), true);
    let mut child = command.spawn().map_err(|e| format!("spawn `{line}`: {e}"))?;
    run.wait(&mut child, &line, input, limit, on_timeout)
}
