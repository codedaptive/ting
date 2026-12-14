//! A real builder on a private pipe needs no listening socket.
#![cfg(unix)]

use crate::process::ManagedChild;
use shared::test_support::TempDir;
use std::io::{BufRead, BufReader};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::{Command, Stdio};
use std::time::Duration;

fn builder(dir: &TempDir) -> ManagedChild {
    let mut child = ManagedChild(Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .arg("builder")
        .current_dir(&dir.path)
        .env("CCTING_STATE_DIR", dir.join("state"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().expect("start builder"));
    let pipe = child.0.stdout.take().unwrap();
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let _ = sent.send((line, reader.into_inner()));
    });
    let (line, pipe) = received.recv_timeout(Duration::from_secs(15)).expect("builder ready");
    child.0.stdout = Some(pipe);
    let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(reply, serde_json::json!({"op":"ready", "pid":child.0.id()}));
    child
}

#[test]
fn child_is_reaped_on_return_panic_and_timeout() {
    let _slot = crate::process_slot::process_slot(true);
    for mode in ["return", "panic", "timeout"] {
        let dir = TempDir::new("builder-lifetime");
        let mut child = builder(&dir);
        let pid = child.0.id() as libc::pid_t;
        assert!(child.0.try_wait().unwrap().is_none());
        let result = catch_unwind(AssertUnwindSafe(move || {
            match mode {
                "panic" => panic!("fixture failure"),
                "timeout" => { child.wait_for_exit(Duration::ZERO).expect("fixture timed out"); }
                _ => (),
            }
            drop(child);
        }));
        assert_eq!(result.is_err(), mode != "return");
        // SAFETY: signal zero observes the process, including an unreaped zombie.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1, "{mode}");
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
}
