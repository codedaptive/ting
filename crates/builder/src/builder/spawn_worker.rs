use std::io::{self, BufRead, BufReader};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use super::WorkerCommand;

pub(super) fn spawn_worker(command: &WorkerCommand) -> io::Result<(Child, ChildStdin, Receiver<String>)> {
    let mut child = Command::new(&command.program)
        .args(&command.args)
        .envs(command.envs.iter().map(|(key, value)| (key, value)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let (send, lines) = mpsc::channel();
    let pipes = child.stdin.take().zip(child.stdout.take());
    let connected = pipes.ok_or_else(|| io::Error::other("missing worker pipe")).and_then(|(input, output)| {
        thread::Builder::new().spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        })?;
        Ok(input)
    });
    match connected {
        Ok(input) => Ok((child, input, lines)),
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(error)
        }
    }
}
