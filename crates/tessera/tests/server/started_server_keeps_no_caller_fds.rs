// codechi:test rit
use crate::botlink_starts_server::StopServer;
use crate::fixture::{init_repo, TempDir};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn zit_a_started_server_keeps_no_caller_fds() {
    let tmp = TempDir::new("started-server-fds");
    let server = StopServer {
        repo: init_repo(&tmp.path.join("repo")),
        state: tmp.path.join("state"),
    };
    let (mut reader, writer) = std::io::pipe().expect("create pipe");
    let writer = if writer.as_raw_fd() == 3 {
        let clone = writer.try_clone().expect("clone pipe writer");
        drop(writer);
        clone
    } else {
        writer
    };
    let write_fd = writer.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccting"));
    command
        .args(["botlink", "ping"])
        .current_dir(&server.repo)
        .env("CCTING_STATE_DIR", &server.state)
        .env_remove("CCTING_MCP_TOOLS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // SAFETY: dup2 is async-signal-safe, and write_fd stays open until spawn returns.
    unsafe {
        command.pre_exec(move || {
            if libc::dup2(write_fd, 3) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().expect("spawn botlink ping");
    drop(writer);
    let status = child.wait().expect("wait for botlink ping");
    assert!(status.success(), "botlink ping failed: {status}");

    let mut stderr = child.stderr.take().expect("piped stderr");
    let (stderr_tx, stderr_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = stderr.read_to_end(&mut Vec::new());
        let _ = stderr_tx.send(result);
    });
    let (pipe_tx, pipe_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = reader.read_to_end(&mut Vec::new());
        let _ = pipe_tx.send(result);
    });
    stderr_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("started server kept the caller's stderr open")
        .expect("read stderr to EOF");
    pipe_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("started server kept the caller's fd 3 open")
        .expect("read fd 3 pipe to EOF");
}
