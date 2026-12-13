//! Sends the test's SIGTERM only while its creation-owned, unreaped leader still anchors the group identity.
//! Signals in-process through unsafe libc FFI, so a starved host cannot delay the send behind a spawned shell.
use std::path::Path;

use super::guard_registry_ready;

pub fn term_group(root: &Path, pgid: u32) {
    // Waits at most 20 s for an owner busy off the lock (teardown or collection); expiry panics with its diagnostic.
    let mut fixtures =
        guard_registry_ready(root).unwrap_or_else(|diagnostic| panic!("{diagnostic}"));
    let fixture = fixtures
        .get_mut(root)
        .expect("the scenario has creation ownership");
    assert!(
        fixture.processes.iter().any(|process| {
            process.child.id() == pgid && process.expected == pgid && process.status.is_none()
        }),
        "SIGTERM requires an unreaped creation-owned group leader"
    );
    // SAFETY: kill takes only integers; the unreaped creation handle pins the target group ID.
    // The send is not exit proof: the caller still observes the group's exit.
    if unsafe { libc::kill(-(pgid as libc::pid_t), libc::SIGTERM) } == -1 {
        // Nothing runs between kill and this read, so errno is still kill's.
        panic!(
            "could not send SIGTERM to process group {pgid}: {}",
            std::io::Error::last_os_error()
        );
    }
}
