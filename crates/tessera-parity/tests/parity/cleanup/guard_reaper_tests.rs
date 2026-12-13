//! Tests that an opted-in child can be reaped before teardown, a stale creation token selects nothing, and
//! non-opted leaders remain reserved for signalling until teardown.
//! Hang guards bound each wait; none of them is a timing assertion. Uses unsafe only for libc::kill (SIGTERM to one
//! test-owned pid, and the non-signalling kill(pid, 0) existence check) and for libc::waitid with WNOWAIT, which
//! observes a test-owned child's exit into a local buffer without reaping it.
use std::mem::MaybeUninit;
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::test_dir::TestDir;

use super::guard_reaper::guard_reap_entry;
use super::guard_spawn_registered::guard_spawn_registered;
use super::{
    clean_command, guard_env, guard_registry, guard_spawn_reaped, guard_teardown, is_alive,
    spawn_detached, spawn_detached_reaped, wait_until, GuardEvent,
};

/// Installs a TERM trap that exits 0, then creates the ready file `$1`, then idles until signalled.
const TERM_EXITS: &str = r#"trap 'exit 0' TERM; : > "$1"; while :; do sleep 0.05; done"#;
/// Leaves a child in the leader's group, records its pid in `$1`, then exits first.
const LEADER_EXITS_FIRST: &str = r#"sleep 300 & printf '%s\n' "$!" > "$1"; exit 0"#;

/// The registry's view of one root: each pending process's pid and status, and the fixture's events.
fn snapshot(root: &Path) -> (Vec<(u32, Option<ExitStatus>)>, Vec<GuardEvent>) {
    let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    fixtures.get(root).map_or_else(Default::default, |fixture| {
        (
            fixture
                .processes
                .iter()
                .map(|p| (p.child.id(), p.status))
                .collect(),
            fixture.events.clone(),
        )
    })
}

fn status_of(root: &Path, pid: u32) -> Option<ExitStatus> {
    snapshot(root)
        .0
        .into_iter()
        .find_map(|(id, status)| (id == pid).then_some(status))
        .flatten()
}

/// kill(pid, 0) and its errno: (0, _) while the kernel still holds the pid, a zombie included.
fn kill_probe(pid: u32) -> (i32, Option<i32>) {
    let target = libc::pid_t::try_from(pid).expect("a pid fits pid_t");
    let returned = unsafe { libc::kill(target, 0) };
    (returned, std::io::Error::last_os_error().raw_os_error())
}

/// Blocks in waitid(P_PID, pid, WEXITED | WNOWAIT), retrying on EINTR, until the child has exited, leaving it
/// unreaped. A thread runs the wait so a receive timeout can bound it as a hang guard; Err is waitid's errno, or 0
/// if unavailable.
fn exited_unreaped(pid: u32, hang_guard_secs: u64) -> Option<Result<(), i32>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut info = MaybeUninit::<libc::siginfo_t>::zeroed();
        let outcome = loop {
            // SAFETY: info is writable, properly aligned storage for siginfo_t; waitid does not retain its pointer.
            let returned = unsafe {
                libc::waitid(libc::P_PID, pid, info.as_mut_ptr(), libc::WEXITED | libc::WNOWAIT)
            };
            if returned == 0 {
                break Ok(());
            }
            match std::io::Error::last_os_error().raw_os_error() {
                Some(libc::EINTR) => continue,
                errno => break Err(errno.unwrap_or(0)),
            }
        };
        let _ = sender.send(outcome);
    });
    receiver.recv_timeout(Duration::from_secs(hang_guard_secs)).ok()
}

fn read_pid(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path)
        .ok()?
        .strip_suffix('\n')?
        .parse()
        .ok()
}

fn an_opted_in_child_that_exits_on_sigterm_is_reaped_before_any_teardown() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-reaper-sigterm");
    let ready = root.path.join("ready");
    let pid = spawn_detached_reaped(
        &root.path,
        &["/bin/sh", "-c", TERM_EXITS, "sh", ready.to_str().unwrap()],
        &guard_env(),
    );
    assert!(wait_until(5, || ready.exists()), "child {pid} never became ready");
    let target = libc::pid_t::try_from(pid).expect("a pid fits pid_t");
    assert_eq!(unsafe { libc::kill(target, libc::SIGTERM) }, 0, "SIGTERM to {pid} failed");
    // Hang guard only: wait for the reaper to record the exit, without asserting how quickly it runs.
    let reaped = wait_until(10, || {
        let (_, events) = snapshot(&root.path);
        status_of(&root.path, pid).is_some_and(|status| {
            events.contains(&GuardEvent::ChildStatus(pid, Ok(Some(status))))
        })
    });
    let (processes, events) = snapshot(&root.path);
    assert!(
        reaped,
        "opted-in child {pid} exited on SIGTERM but its zombie persisted unreaped for 10 s: \
         processes={processes:?} events={events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, GuardEvent::Signal(_))),
        "a teardown signal preceded the reap: {events:?}"
    );
    assert_eq!(
        kill_probe(pid),
        (-1, Some(libc::ESRCH)),
        "reaped child {pid} is still known to the kernel"
    );
}

/// Guard test: a stale token selects nothing even when a later entry is reapable: B is opted in, exited and unreaped (a zombie with
/// no waiter of its own), so a selector that ignored the token would reap it. The positive control then reaps B by its
/// own token, proving the entry was reapable all along.
fn a_stale_token_never_selects_a_later_entry() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-reaper-stale");
    let env = guard_env();
    let (pid_a, tok_a) = guard_spawn_reaped(
        &root.path,
        clean_command("sleep", &env).arg("300").stdin(Stdio::null()),
    )
    .expect("A starts");
    let first = guard_teardown(&root.path, false);
    assert!(first.diagnostic.is_none(), "{first:?}");
    assert!(
        !snapshot(&root.path).0.iter().any(|(id, _)| *id == pid_a),
        "A's entry survived its teardown"
    );
    let (pid_b, tok_b) = guard_spawn_registered(
        &root.path,
        clean_command("/usr/bin/true", &env).stdin(Stdio::null()),
        true,
    )
    .expect("B starts");
    // Hang guard only: B exits immediately; WNOWAIT leaves it a zombie for the registry to reap.
    assert_eq!(exited_unreaped(pid_b, 10), Some(Ok(())), "B {pid_b} did not exit");
    // An exited, unreaped child not opted in: anything that reaps it was wrongly selected.
    let zombie = spawn_detached(&root.path, &["/bin/sh", "-c", "exit 0"], &env);
    assert!(wait_until(5, || !is_alive(zombie)), "{zombie} did not exit");
    assert_ne!(tok_a, tok_b, "creation tokens repeat");
    let before = snapshot(&root.path);
    assert_eq!(status_of(&root.path, pid_b), None, "B was reaped before the stale token was tried");

    let selected = guard_reap_entry(&root.path, tok_a);
    let after = snapshot(&root.path);
    assert!(!selected, "stale token {tok_a} selected an entry");
    assert_eq!(before, after, "a stale token changed a later entry's status or the fixture's events");
    assert_eq!(kill_probe(pid_b).0, 0, "B {pid_b} left the kernel after the stale-token call");

    // Positive control: B's own token reaps it, so the stale token passed over a reapable entry.
    assert!(guard_reap_entry(&root.path, tok_b), "B's own token {tok_b} did not select it");
    let (_, events) = snapshot(&root.path);
    assert!(status_of(&root.path, pid_b).is_some(), "B's status was not recorded");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GuardEvent::ChildStatus(pid, Ok(Some(_))) if *pid == pid_b)),
        "no ChildStatus event for B: {events:?}"
    );
    assert_eq!(kill_probe(pid_b), (-1, Some(libc::ESRCH)), "reaped B {pid_b} is still known to the kernel");

    let last = guard_teardown(&root.path, false);
    assert!(last.diagnostic.is_none(), "{last:?}");
    assert_eq!(kill_probe(zombie), (-1, Some(libc::ESRCH)), "teardown did not reap {zombie}");
}

fn a_non_opted_leader_that_exits_first_still_has_its_group_signalled_at_teardown() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-reaper-non-opted");
    let ack = root.path.join("child.pid");
    let leader = spawn_detached(
        &root.path,
        &["/bin/sh", "-c", LEADER_EXITS_FIRST, "leader", ack.to_str().unwrap()],
        &guard_env(),
    );
    assert!(
        wait_until(5, || read_pid(&ack).is_some() && !is_alive(leader)),
        "leader {leader} did not exit after starting its child"
    );
    let child = read_pid(&ack).expect("the acknowledged child pid");
    assert!(
        status_of(&root.path, leader).is_none() && is_alive(child),
        "the non-opted leader was reaped, or its child died, before teardown"
    );
    let report = guard_teardown(&root.path, false);
    let at = |wanted: &GuardEvent| report.events.iter().position(|e| e == wanted);
    let signalled = at(&GuardEvent::Signal(leader));
    let reaped = report
        .events
        .iter()
        .position(|e| matches!(e, GuardEvent::ChildStatus(pid, Ok(Some(_))) if *pid == leader));
    assert!(report.diagnostic.is_none(), "{report:?}");
    assert!(
        signalled.is_some_and(|s| reaped.is_some_and(|r| s < r)),
        "the exited leader's group was not signalled before its reap: {:?}",
        report.events
    );
    assert!(at(&GuardEvent::GroupExited(leader)).is_some(), "{report:?}");
    assert!(!is_alive(child), "group member {child} outlived teardown");
}

/// Evidence: narrows the race, does not order it against the Node tool. A child not opted in that exits stays a
/// zombie, so kill(pid, 0) succeeds until teardown reaps it.
fn a_non_opted_child_that_exits_stays_a_zombie_until_teardown() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-reaper-zombie");
    let pid = spawn_detached(&root.path, &["/bin/sh", "-c", "exit 0"], &guard_env());
    assert!(wait_until(5, || !is_alive(pid)), "{pid} did not exit");
    let zombie = kill_probe(pid);
    let report = guard_teardown(&root.path, false);
    assert_eq!(zombie.0, 0, "the exited child left the kernel before teardown: {zombie:?}");
    assert!(report.diagnostic.is_none(), "{report:?}");
    assert_eq!(kill_probe(pid), (-1, Some(libc::ESRCH)), "teardown did not reap {pid}");
}

case_table! {
    an_opted_in_child_that_exits_on_sigterm_is_reaped_before_any_teardown,
    a_stale_token_never_selects_a_later_entry,
    a_non_opted_leader_that_exits_first_still_has_its_group_signalled_at_teardown,
    a_non_opted_child_that_exits_stays_a_zombie_until_teardown,
}
