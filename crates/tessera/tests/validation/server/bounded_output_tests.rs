// codechi:test rit
use crate::bounded_output::bounded_output;
use std::panic::AssertUnwindSafe;
use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn validation_a_child_past_its_limit_is_killed_and_the_panic_names_it() {
    let _slot = crate::process_slot::process_slot(false);
    let mut command = Command::new("sh");
    command.args(["-c", "echo started >&2; sleep 30"]);
    let start = Instant::now();
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        bounded_output(&mut command, None, Duration::from_secs(2))
    }));
    let elapsed = start.elapsed();
    let payload = result.expect_err("a child past its limit must cause a panic");
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .expect("panic payload must be a string");
    assert!(message.contains("`sh -c echo started >&2; sleep 30`"), "{message}");
    assert!(message.contains("killed after "), "{message}");
    assert!(message.contains(" elapsed"), "{message}");
    assert!(
        message
            .split_once("stderr so far:")
            .is_some_and(|(_, stderr)| stderr.contains("started")),
        "{message}"
    );
    let pid: libc::pid_t = message
        .split_once("pid ")
        .expect("panic must name the child pid")
        .1
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap()
        .parse()
        .expect("child pid must be numeric");
    // SAFETY: Signal 0 checks whether the named process exists without sending a signal.
    assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    assert!(elapsed < Duration::from_secs(20), "call took {elapsed:?}");
}
