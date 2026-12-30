// codechi:test rit
use crate::bounded_child::bounded_child_wait;
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn bounded_child_wait_drains_stderr_and_limits_pipes_held_after_exit() {
    let _slot = crate::process_slot::process_slot(false);
    let folder = std::env::current_dir().unwrap();
    for (script, expected) in [
        ("echo gone >&2", Some(&b"gone\n"[..])),
        ("sleep 30 & echo $! >&2; exit 0", None),
    ] {
        let mut child = Command::new("sh")
            .args(["-c", script])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let result = bounded_child_wait(
            &mut child,
            &format!("sh -c {script}"),
            &folder,
            Duration::from_secs(2),
            &mut String::new,
        );
        if let Some(expected) = expected {
            let (status, stderr) = result.unwrap();
            assert!(status.success(), "{script}: {status}");
            assert_eq!(stderr, expected, "{script}");
            continue;
        }
        let message = result.unwrap_err();
        assert!(message.contains("pipes still open after exit"), "{message}");
        let pid: libc::pid_t = message
            .split_once("stderr so far:\n")
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        assert!(pid > 0);
        // SAFETY: The shell reported the positive pid of the sleeper it started for this test.
        assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
    }
}
