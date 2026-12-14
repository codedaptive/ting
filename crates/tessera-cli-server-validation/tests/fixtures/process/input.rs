//! Collect both pipes while the command runs, keeping the child guarded through all I/O.
use crate::process::ManagedChild;
use std::io::{ErrorKind, Read, Write};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

fn drain(mut pipe: impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    pipe.read_to_end(&mut bytes).unwrap();
    bytes
}

/// A command that ignores stdin may close it early. The caller still checks its output and status.
pub(crate) fn with_input(command: &mut Command, input: &[u8]) -> Output {
    std::thread::scope(|scope| {
        let mut child = ManagedChild(command.stdin(Stdio::piped())
            .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let stdout = child.0.stdout.take().unwrap();
        let stderr = child.0.stderr.take().unwrap();
        let out = scope.spawn(move || drain(stdout));
        let err = scope.spawn(move || drain(stderr));
        let mut stdin = child.0.stdin.take().unwrap();
        let writer = scope.spawn(move || stdin.write_all(input));
        let status = child.wait_for_exit(Duration::from_secs(60)).expect("CLI did not exit");
        if let Err(error) = writer.join().unwrap() {
            assert_eq!(error.kind(), ErrorKind::BrokenPipe, "stdin write: {error}");
        }
        Output { status, stdout: out.join().unwrap(), stderr: err.join().unwrap() }
    })
}
