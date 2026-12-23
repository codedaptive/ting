// codechi:test zit
#![cfg(unix)]

mod integration {
    use super::super::{
        arm_stop_signal, end_by_repeated_stop_signal, repeated_stop_signal, wait_for_stop_signal,
    };
    use std::io::Write;
    use std::os::unix::process::ExitStatusExt;
    use std::time::{Duration, Instant};

    const MARKER: &str = "stop-signal child: assertion passed";

    fn write_marker() {
        let mut stdout = std::io::stdout().lock();
        writeln!(stdout, "{MARKER}").unwrap();
        stdout.flush().unwrap();
    }

    fn sigterm_disposition() -> libc::sighandler_t {
        // SAFETY: a zeroed sigaction is valid storage for sigaction's output.
        let mut old = unsafe { std::mem::zeroed::<libc::sigaction>() };
        // SAFETY: old is writable; a null action queries without changing the disposition.
        let rc = unsafe { libc::sigaction(libc::SIGTERM, std::ptr::null(), &mut old) };
        assert_eq!(rc, 0, "sigaction query");
        old.sa_sigaction
    }

    fn raise_sigterm_after_arming() -> std::thread::JoinHandle<()> {
        let initial = sigterm_disposition();
        std::thread::spawn(move || {
            while sigterm_disposition() == initial {
                std::thread::sleep(Duration::from_millis(1));
            }
            // SAFETY: this signal is intentionally directed at the child once it is armed.
            unsafe { libc::raise(libc::SIGTERM) };
        })
    }

    fn run_child(test: &str) -> (std::process::ExitStatus, String) {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--test-threads=1"])
            .env(CHILD, "1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("child test {test} did not terminate");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        let mut out = String::from_utf8_lossy(&output.stdout).into_owned();
        out.push_str(&String::from_utf8_lossy(&output.stderr));
        (output.status, out)
    }

    fn assert_child_killed_by(test: &str, signal: i32) {
        let (status, out) = run_child(test);
        assert!(
            out.contains(MARKER),
            "child died before its assertion passed: {out}"
        );
        assert_eq!(
            status.signal(),
            Some(signal),
            "child status: {status}; output: {out}"
        );
    }

    #[test]
    fn sigterm_has_default_action_after_signal_stop() {
        if std::env::var(CHILD).is_ok() {
            let raiser = raise_sigterm_after_arming();
            arm_stop_signal();
            assert_eq!(wait_for_stop_signal(&|| None), "SIGTERM");
            raiser.join().unwrap();
            // SAFETY: this signal is intentionally directed at the child.
            unsafe { libc::raise(libc::SIGTERM) };
            assert!(repeated_stop_signal());
            write_marker();
            end_by_repeated_stop_signal();
            return;
        }
        assert_child_killed_by(
            "daemon::wait_for_stop_signal_tests::integration::sigterm_has_default_action_after_signal_stop",
            libc::SIGTERM,
        );
    }

    #[test]
    fn sigint_has_default_action_after_requested_stop() {
        if std::env::var(CHILD).is_ok() {
            arm_stop_signal();
            let reason = wait_for_stop_signal(&|| Some("install changed"));
            assert_eq!(reason, "install changed");
            // SAFETY: this signal is intentionally directed at the child.
            unsafe { libc::raise(libc::SIGINT) };
            assert!(repeated_stop_signal());
            write_marker();
            end_by_repeated_stop_signal();
            return;
        }
        assert_child_killed_by(
            "daemon::wait_for_stop_signal_tests::integration::sigint_has_default_action_after_requested_stop",
            libc::SIGINT,
        );
    }

    const CHILD: &str = "CCTING_STOP_SIGNAL_CHILD";

    #[test]
    fn child_returns_the_signal_it_receives() {
        if std::env::var(CHILD).is_err() {
            return;
        }
        arm_stop_signal();
        // SAFETY: this signal is intentionally directed at the child, armed, with no wait running.
        unsafe { libc::raise(libc::SIGTERM) };
        assert_eq!(wait_for_stop_signal(&|| None), "SIGTERM");
        assert!(!repeated_stop_signal());
    }

    #[test]
    fn child_returns_the_requested_stop() {
        if std::env::var(CHILD).is_err() {
            return;
        }
        arm_stop_signal();
        assert_eq!(
            wait_for_stop_signal(&|| Some("install changed")),
            "install changed"
        );
    }

    #[test]
    fn requested_stop_ends_the_wait_without_a_signal() {
        let (status, out) = run_child(
            "daemon::wait_for_stop_signal_tests::integration::child_returns_the_requested_stop",
        );
        assert!(status.success(), "{out}");
        assert!(out.contains("1 passed"), "{out}");
    }

    #[test]
    fn sigterm_ends_the_wait_instead_of_the_process() {
        let (status, out) = run_child(
            "daemon::wait_for_stop_signal_tests::integration::child_returns_the_signal_it_receives",
        );
        assert!(status.success(), "{out}");
        assert!(out.contains("1 passed"), "{out}");
    }
}
