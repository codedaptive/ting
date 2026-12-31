// codechi:test rit
use crate::bounded_child::bounded_run;
use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn bounded_run_captures_streams_and_kills_the_group_holding_pipes_after_exit() {
    let _slot = crate::process_slot::process_slot(false);
    let limit = Duration::from_secs(2);
    for (program, args, input, stdout, stderr) in [
        (
            "sh",
            &["-c", "printf out; printf err >&2"][..],
            None,
            b"out",
            &b"err"[..],
        ),
        ("cat", &[][..], Some(&b"abc"[..]), b"abc", &b""[..]),
    ] {
        let output = bounded_run(
            Command::new(program).args(args),
            input,
            limit,
            &mut String::new,
        )
        .unwrap_or_else(|evidence| panic!("{evidence}"));
        assert!(output.status.success(), "{program}: {}", output.status);
        assert_eq!(output.stdout, stdout, "{program}");
        assert_eq!(output.stderr, stderr, "{program}");
    }

    let mut calls = 0;
    let message = bounded_run(
        Command::new("sh").args(["-c", "sleep 30 & echo $! >&2; exit 0"]),
        None,
        limit,
        &mut || {
            calls += 1;
            "timeout hook ran".into()
        },
    )
    .unwrap_err();
    assert!(message.contains("pipes still open after exit"), "{message}");
    assert_eq!(calls, 1);
    assert!(message.ends_with("\ntimeout hook ran"), "{message}");
    let pid: libc::pid_t = message
        .split_once("stderr so far:\n")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(pid > 0);
    let started = Instant::now();
    loop {
        // SAFETY: Signal zero probes the reported grandchild pid without sending a signal.
        let result = unsafe { libc::kill(pid, 0) };
        if result == -1 || started.elapsed() >= Duration::from_secs(1) {
            let error = std::io::Error::last_os_error();
            assert_eq!(result, -1, "grandchild {pid} survived");
            assert_eq!(error.raw_os_error(), Some(libc::ESRCH));
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
