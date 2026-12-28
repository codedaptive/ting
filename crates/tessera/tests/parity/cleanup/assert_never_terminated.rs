use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::{guard_registry, guard_registry_ready};

fn reaped_status(root: &Path, pid: u32) -> Option<ExitStatus> {
    guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(root)?
        .processes
        .iter()
        .find(|process| process.child.id() == pid)?
        .status
}

pub(super) fn assert_never_terminated(root: &Path, role: &str, pid: u32, bound: Duration) {
    {
        let fixtures =
            guard_registry_ready(root).unwrap_or_else(|diagnostic| panic!("{diagnostic}"));
        let unreaped = fixtures.get(root).is_some_and(|fixture| {
            fixture
                .processes
                .iter()
                .any(|process| process.child.id() == pid && process.status.is_none())
        });
        if unreaped {
            Command::new("/bin/kill")
                .args(["-WINCH", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("kill runs");
        }
    }
    let end = Instant::now() + bound;
    let status = loop {
        if let Some(status) = reaped_status(root, pid) {
            break status;
        }
        assert!(
            Instant::now() < end,
            "the {role} stand-in (pid {pid}) recorded no exit status within {bound:?} after the probe: a hang"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_ne!(
        status.signal(),
        Some(libc::SIGTERM),
        "the stop sent SIGTERM to the unproven {role} (pid {pid}): it died of SIGTERM ({status:?})"
    );
    assert_eq!(
        status.code(),
        Some(0),
        "the {role} stand-in (pid {pid}) did not exit 0 on the probe: {status:?}"
    );
}
