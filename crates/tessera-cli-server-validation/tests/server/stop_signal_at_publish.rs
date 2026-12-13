//! A stop signal at lock publication still shuts the machine server down cleanly.
#![cfg(unix)]

use crate::fixture::TempDir;
use crate::process_slot::process_slot;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const HANG_GUARD: Duration = Duration::from_secs(60);

struct ServerChild(Child);

impl Drop for ServerChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn zit_a_sigterm_right_after_the_lock_appears_removes_the_lock_and_socket() {
    let _slot = process_slot(false);
    for round in 0..10 {
        let state = TempDir::new("stop-publish");
        let paths = ::server_host_daemon::daemon::ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &state.path).unwrap();
        let mut server = ServerChild(
            Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
                .args(["serve", "--mcp"])
                .env("CCTING_DAEMON_INTERNAL", "1")
                .env("CCTING_STATE_DIR", &state.path)
                .env_remove("CCTING_NO_DAEMON")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn machine server"),
        );
        let deadline = Instant::now() + HANG_GUARD;
        while !paths.pid_file.exists() {
            assert!(Instant::now() < deadline, "server did not publish its lock in round {round}");
            std::thread::yield_now();
        }
        // SAFETY: the pid belongs to the unreaped child started by this test.
        assert_eq!(unsafe { libc::kill(server.0.id() as libc::pid_t, libc::SIGTERM) }, 0);

        let deadline = Instant::now() + HANG_GUARD;
        let status = loop {
            if let Some(status) = server.0.try_wait().expect("wait for machine server") {
                break status;
            }
            assert!(Instant::now() < deadline, "server did not exit after SIGTERM in round {round}");
            std::thread::sleep(Duration::from_millis(1));
        };
        let remaining_sockets: Vec<_> = paths.sockets.iter().filter(|path| path.exists()).cloned().collect();
        // Fallback sockets can be outside the temporary state directory.
        for socket in &remaining_sockets {
            std::fs::remove_file(socket).expect("remove leftover test socket");
        }
        assert_eq!(status.code(), Some(0), "round {round}: exit {status:?}, signal {:?}", status.signal());
        assert!(!paths.pid_file.exists(), "round {round}: server lock remains");
        assert!(remaining_sockets.is_empty(), "round {round}: server sockets remain: {remaining_sockets:?}");
    }
}
