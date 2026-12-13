//! Real setup failures and controlled backend failures exercise the same owning boundary as Reaper and TestDir.
//! Evidence is captured before each regression releases only its own retained resources through creation handles.
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::test_dir::TestDir;

use super::{
    clean_command, guard_audit, guard_env, guard_evidence_pid, guard_force_stop,
    guard_observation_script, guard_probe_classify, guard_probe_group_absent, guard_registry,
    guard_replay, guard_spawn, guard_teardown, guard_teardown_with, is_alive, spawn_detached,
    wait_until, GuardEvent, GuardObservationClock, GuardObservationController,
    GuardObservationProbe, GuardObservationStep, GuardReport, GuardSignal, Reaper,
};

#[path = "guard_observation_tests.rs"]
pub(super) mod guard_observation_tests;

fn guard_setup_then_fail(root: &Path, pid: &mut u32) -> Result<(), String> {
    *pid = spawn_detached(root, &["sleep", "300"], &guard_env());
    Err("the builder never answered".to_string())
}

fn assert_order(events: &[GuardEvent], pid: u32) {
    let exited = events
        .iter()
        .position(|e| *e == GuardEvent::ExitProved(pid));
    let deleted = events
        .iter()
        .position(|e| matches!(e, GuardEvent::Deleted(_)));
    assert!(
        exited.is_some_and(|at| deleted.is_some_and(|gone| at < gone)),
        "the folder was deleted before child {pid}'s exit was proved: {events:?}"
    );
}

fn guard_first_child_is_stopped_before_its_folder_when_setup_panics() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let mut made = PathBuf::new();
    let mut pids = Vec::new();
    let mut audit = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let root = TestDir::new("guard-unwind");
        made = root.path.clone();
        audit = Some(guard_audit(&root.path));
        pids.push(spawn_detached(&root.path, &["sleep", "300"], &guard_env()));
        pids.push(spawn_detached(&root.path, &["sleep", "300"], &guard_env()));
        // No Reaper has been constructed: both results must already belong to the sandbox.
        panic!("setup failed after its children started");
    }));
    let alive = pids.iter().any(|pid| is_alive(*pid));
    let removed = !made.exists();
    let events = audit.unwrap().lock().unwrap().clone();
    guard_force_stop(&made);
    assert!(outcome.is_err(), "the setup did not panic");
    assert!(
        !alive,
        "a child outlived the unwind that removed its folder"
    );
    assert!(removed, "{} survived the unwind", made.display());
    for pid in pids {
        assert_order(&events, pid);
    }
}

fn guard_first_child_is_stopped_before_its_folder_when_setup_returns_an_error() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-error");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let mut pid = 0;
    let result = guard_setup_then_fail(&path, &mut pid);
    drop(root);
    let alive = is_alive(pid);
    let removed = !path.exists();
    let events = audit.lock().unwrap().clone();
    guard_force_stop(&path);
    assert!(result.is_err(), "the setup did not fail");
    assert!(
        !alive,
        "child {pid} outlived the failed setup that removed its folder"
    );
    assert!(removed, "{} survived the failed setup", path.display());
    assert_order(&events, pid);
}

fn guard_a_failed_second_spawn_keeps_the_first_result_owned() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-second-spawn");
    let path = root.path.clone();
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let failed = guard_spawn(
        &path,
        &mut clean_command("/no-such-parity-process", &guard_env()),
    );
    drop(root);
    let alive = is_alive(pid);
    let removed = !path.exists();
    guard_force_stop(&path);
    assert!(failed.is_err(), "the deliberately missing program started");
    assert!(
        !alive,
        "the failed second spawn lost ownership of the first child"
    );
    assert!(removed, "{} survived observed cleanup", path.display());
}

fn guard_teardown_observes_each_exit_before_it_deletes_the_folder() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-ordering");
    let first = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let second = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let report = guard_replay(&root.path, GuardSignal::Kill, &[]);
    let alive = is_alive(first) || is_alive(second);
    let removed = !root.path.exists();
    guard_force_stop(&root.path);
    assert!(report.diagnostic.is_none(), "{report:?}");
    assert!(
        !alive && removed,
        "the observed boundary did not finish teardown"
    );
    assert_order(&report.events, first);
    assert_order(&report.events, second);
}

fn guard_an_unproved_stop_during_an_unwind_keeps_the_folder() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-unproved");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    guard_registry()
        .lock()
        .unwrap()
        .get_mut(&path)
        .unwrap()
        .signal = GuardSignal::ClaimSuccess;
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let root = root;
        let _teardown = Reaper {
            root: root.path.clone(),
        };
        panic!("the original test failure");
    }));
    let kept = path.exists();
    let alive = is_alive(pid);
    let events = audit.lock().unwrap().clone();
    guard_force_stop(&path);
    assert_eq!(
        outcome.unwrap_err().downcast_ref::<&str>(),
        Some(&"the original test failure")
    );
    assert!(
        kept && alive,
        "an unproved stop lost its live child or folder: {events:?}"
    );
    assert!(
        events.iter().any(|event| match event {
            GuardEvent::Retained(root, why) =>
                root == &path
                    && why.contains(&path.display().to_string())
                    && why.contains(&pid.to_string())
                    && why.contains("exit is unproved"),
            _ => false,
        }),
        "missing path/identity/failure diagnostic during unwind: {events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, GuardEvent::Deleted(_) | GuardEvent::ExitProved(_))),
        "{events:?}"
    );
    assert!(
        !is_alive(pid) && !path.exists(),
        "retained fixture was not eventually released"
    );
}

fn guard_a_live_pid_that_is_not_the_owned_process_is_never_signalled() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-identity");
    let outside = TestDir::new("guard-identity-foreign");
    let owned = spawn_detached(&root.path, &["sleep", "300"], &guard_env());
    let unrelated = spawn_detached(&outside.path, &["sleep", "300"], &guard_env());
    // The claimed record names another creation, even though the numeric target is live.
    guard_registry()
        .lock()
        .unwrap()
        .get_mut(&root.path)
        .unwrap()
        .processes[0]
        .expected = unrelated;
    let report = guard_replay(&root.path, GuardSignal::Kill, &[]);
    let kept = root.path.exists();
    let alive = is_alive(unrelated) && is_alive(owned);
    guard_force_stop(&root.path);
    drop(outside);
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_))),
        "{report:?}"
    );
    assert!(
        kept && alive,
        "identity mismatch was not fail-closed: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("identity mismatch must surface a diagnostic");
    assert!(
        why.contains("creation identity mismatch")
            && why.contains(&root.path.display().to_string()),
        "{why}"
    );
}

fn guard_a_tool_named_only_by_a_pid_file_is_never_signalled() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-pid-file");
    let outside = TestDir::new("guard-pid-file-foreign");
    let tool = spawn_detached(&outside.path, &["sleep", "300"], &guard_env());
    root.write("tool.pid", &format!("{tool}\n"));
    let named: u32 = root.read("tool.pid").trim().parse().unwrap();
    let report = guard_replay(&root.path, GuardSignal::Kill, &[named]);
    let kept = root.path.exists();
    let alive = is_alive(tool);
    guard_force_stop(&root.path);
    drop(outside);
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_))),
        "{report:?}"
    );
    assert!(
        kept && alive,
        "a pid file alone granted teardown authority: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("unowned PID must surface a diagnostic");
    assert!(
        why.contains("no creation ownership") && why.contains(&root.path.display().to_string()),
        "{why}"
    );
}

/// The leader starts its child in its own group (`$3`, with the ack path as `$1` and the release path as `$2`), then
/// waits for it, or exits at once when the test means to reap the leader while the child lives.
const LEADER_WAIT: &str = r#"sh -c "$3" child "$1" "$2" & wait"#;
const LEADER_EXIT: &str = r#"sh -c "$3" child "$1" "$2" & exit 0"#;
/// The child acknowledges by writing its own pid, then becomes `sleep` under that same pid.
const CHILD_SLEEP: &str = r#"printf '%s\n' "$$" > "$1"; exec sleep 300"#;
/// Acknowledges, then waits for the release file for at most 600 iterations of `sleep 0.05`; scheduling adds wall time.
const CHILD_HOLD: &str = r##"printf '%s\n' "$$" > "$1"; i=0; while [ ! -e "$2" ] && [ "$i" -lt 600 ]; do sleep 0.05; i=$((i+1)); done"##;
/// Numeric-pid metadata is diagnostic only: ps birth precision cannot prove creation continuity or grant signalling.
/// An ESRCH-corroborated absence or an observed zombie counts as gone; failed observations remain unknown.
#[derive(Debug)]
enum Seen {
    Gone(String),
    Live {
        ppid: u32,
        pgid: u32,
        stat: String,
        birth: String,
    },
    Unknown(String),
}

fn observe(root: &Path, pid: u32, deadline: Instant) -> Seen {
    let text = match guard_evidence_pid(root, pid, deadline) {
        Ok(text) => text,
        Err(error) => return Seen::Unknown(bounded(&error)),
    };
    if text == format!("absent errno={}", libc::ESRCH) {
        return Seen::Gone(text);
    }
    let fields: Vec<&str> = text.split_whitespace().collect();
    match fields.as_slice() {
        [ppid, pgid, stat, birth @ ..] if birth.len() == 5 => {
            match (ppid.parse::<u32>(), pgid.parse::<u32>()) {
                (Ok(ppid), Ok(pgid)) if stat.starts_with('Z') => Seen::Gone(bounded(&format!(
                    "zombie ppid={ppid} pgid={pgid} stat={stat} birth={}",
                    birth.join(" ")
                ))),
                (Ok(ppid), Ok(pgid)) => Seen::Live {
                    ppid,
                    pgid,
                    stat: bounded(stat),
                    birth: bounded(&birth.join(" ")),
                },
                _ => Seen::Unknown(bounded(&format!("unparsed ps output: {text}"))),
            }
        }
        _ => Seen::Unknown(bounded(&format!("unparsed ps output: {text}"))),
    }
}

fn bounded(text: &str) -> String {
    text.chars().take(120).collect()
}

fn phase_deadline() -> Instant {
    // The 20 s hang allowance is shared by every direct ps child in this evidence phase.
    Instant::now() + Duration::from_secs(20)
}

fn read_ack(ack: &Path) -> Result<u32, String> {
    let mut text = String::new();
    std::fs::File::open(ack)
        .and_then(|file| file.take(64).read_to_string(&mut text))
        .map_err(|e| bounded(&format!("ack read: {e}")))?;
    text.strip_suffix('\n')
        .ok_or("ack has no complete line")?
        .parse::<u32>()
        .map_err(|e| bounded(&format!("ack parse: {e}")))
        .and_then(|pid| {
            if pid > 1 {
                Ok(pid)
            } else {
                Err("ack pid is not a child identity".to_string())
            }
        })
}

/// One `probe` once the leader is reaped, then a logical point past the deadline, so a pending answer ends the
/// observation by the scripted clock instead of the real one.
fn probe_then_expired(root: &Path, probe: GuardObservationProbe) -> GuardObservationController {
    let ms = Duration::from_millis;
    guard_observation_script(
        root,
        vec![
            GuardObservationStep {
                probe,
                before: GuardObservationClock::BeforeDeadline(ms(200)),
                after: GuardObservationClock::BeforeDeadline(ms(150)),
            },
            GuardObservationStep {
                probe: GuardObservationProbe::RealKernel,
                before: GuardObservationClock::AfterDeadline(ms(10)),
                after: GuardObservationClock::AfterDeadline(ms(10)),
            },
        ],
    )
}

fn root_absent(path: &Path) -> Result<bool, String> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(bounded(&format!("root observation: {e}"))),
    }
}

/// Repeats the shared boundary until it finishes or its bound passes. The boundary catches observation panics, and its
/// retention line is an eprintln!, which cannot panic under the default capture and, uncaptured, panics only if the
/// write to stderr fails; so it can run during unwind.
fn settle(root: &Path) -> GuardReport {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        let report = guard_teardown(root, true);
        if report.diagnostic.is_none() || Instant::now() >= end {
            return report;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Primary observations precede release and settlement; `released` and `finish` record the subsequent cleanup.
#[derive(Debug)]
struct Descendant {
    unwind: bool,
    leader: u32,
    ready: bool,
    ack: Result<u32, String>,
    before: Seen,
    leader_before: Seen,
    grandchild_after: Seen,
    leader_after: Seen,
    root_removed: Result<bool, String>,
    unwound: bool,
    events: Vec<GuardEvent>,
    released: bool,
    finish: GuardReport,
}

fn run_descendant(unwind: bool) -> Descendant {
    let release = TestDir::new("guard-descendant-release");
    let root = TestDir::new("guard-descendant");
    let path = root.path.clone();
    let audit = guard_audit(&path);
    let ack = path.join("grandchild.pid");
    let release_file = release.path.join("release");
    let leader = spawn_detached(
        &path,
        &[
            "sh",
            "-c",
            LEADER_WAIT,
            "leader",
            ack.to_str().unwrap(),
            release_file.to_str().unwrap(),
            CHILD_SLEEP,
        ],
        &guard_env(),
    );
    let ready = wait_until(3, || read_ack(&ack).is_ok());
    let ack = read_ack(&ack);
    let grandchild = ack.as_ref().ok().copied();
    let deadline = phase_deadline();
    let before = grandchild.map_or_else(
        || Seen::Unknown("no child acknowledgement".to_string()),
        |pid| observe(&path, pid, deadline),
    );
    let leader_before = observe(&path, leader, deadline);
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let root = root;
        let _reaper = Reaper {
            root: root.path.clone(),
        };
        if unwind {
            panic!("descendant fixture unwinds");
        }
    }));
    let deadline = phase_deadline();
    let grandchild_after = grandchild.map_or_else(
        || Seen::Unknown("no child acknowledgement".to_string()),
        |pid| observe(&path, pid, deadline),
    );
    let leader_after = observe(&path, leader, deadline);
    let root_removed = root_absent(&path);
    let events = audit.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // Every primary predicate and the actual boundary facts are captured before release or settlement.
    let _ = std::fs::write(&release_file, b"");
    let deadline = phase_deadline();
    let released = grandchild.is_some_and(|pid| {
        wait_until(5, || matches!(observe(&path, pid, deadline), Seen::Gone(_)))
    });
    let finish = settle(&path);
    Descendant {
        unwind,
        leader,
        ready,
        ack,
        before,
        leader_before,
        grandchild_after,
        leader_after,
        root_removed,
        unwound: outcome.is_err(),
        events,
        released,
        finish,
    }
}

/// Each predicate that does not hold, by name, with its observed state. Empty when teardown was complete.
fn failed_predicates(d: &Descendant) -> Vec<String> {
    let mut failed = Vec::new();
    if !d.ready {
        failed.push("ready=false".to_string());
    }
    failed.extend(owned_group(d));
    failed.extend(gone_failure("grandchild_gone", &d.grandchild_after));
    failed.extend(gone_failure("leader_gone", &d.leader_after));
    if d.root_removed != Ok(true) {
        failed.push(bounded(&format!("root_removed={:?}", d.root_removed)));
    }
    if !exit_before_delete(&d.events, d.leader) {
        failed.push("exit_before_delete=false".to_string());
    }
    if d.unwound != d.unwind {
        failed.push(format!("unwound={}", d.unwound));
    }
    failed
}

fn owned_group(d: &Descendant) -> Option<String> {
    match &d.before {
        Seen::Live { ppid, pgid, .. } if *ppid == d.leader && *pgid == d.leader => None,
        Seen::Live {
            ppid,
            pgid,
            stat,
            birth,
        } => Some(bounded(&format!(
            "owned_group=false ppid={ppid} pgid={pgid} stat={stat} leader={} birth={birth}",
            d.leader
        ))),
        Seen::Gone(why) => Some(bounded(&format!(
            "owned_group=false (gone before teardown: {why})"
        ))),
        Seen::Unknown(why) => Some(bounded(&format!("owned_group=unknown ({why})"))),
    }
}

fn gone_failure(name: &str, seen: &Seen) -> Option<String> {
    match seen {
        Seen::Gone(_) => None,
        Seen::Live {
            ppid,
            pgid,
            stat,
            birth,
        } => Some(bounded(&format!(
            "{name}=live ppid={ppid} pgid={pgid} stat={stat} birth={birth}"
        ))),
        Seen::Unknown(why) => Some(bounded(&format!("{name}=unknown ({why})"))),
    }
}

fn exit_before_delete(events: &[GuardEvent], leader: u32) -> bool {
    let at = |wanted: GuardEvent| events.iter().position(|e| *e == wanted);
    let deleted = events
        .iter()
        .position(|e| matches!(e, GuardEvent::Deleted(_)));
    matches!(
        (
            at(GuardEvent::GroupExited(leader)),
            at(GuardEvent::ExitProved(leader)),
            deleted
        ),
        (Some(group), Some(exit), Some(gone)) if group < gone && exit < gone
    )
}

fn guard_descendant_exit_before_delete(unwind: bool) {
    let d = run_descendant(unwind);
    let failed = failed_predicates(&d);
    assert!(
        failed.is_empty(),
        "descendant teardown was incomplete: {}; {}",
        failed.join("; "),
        descendant_diagnostic(&d)
    );
    assert!(
        d.released && d.finish.diagnostic.is_none(),
        "resource release unproved: {}",
        descendant_diagnostic(&d)
    );
    assert_order(&d.events, d.leader);
    assert_raw_facts_before_delete(&d);
}

fn assert_raw_facts_before_delete(d: &Descendant) {
    let events = &d.events;
    let leader = d.leader;
    let diagnostic = format!(
        "failed=[{}]; {}",
        failed_predicates(d).join("; "),
        descendant_diagnostic(d)
    );
    let Some(before_delete) = events.iter().position(|event| matches!(event,
        GuardEvent::PreDelete(_, owned) if owned.iter().any(|proof|
            proof.pid == leader && proof.expected == leader && proof.group.pgid == leader
                && proof.group.returned == Some(-1) && proof.group.errno == Some(libc::ESRCH)
                && proof.group.absent == Ok(true)
                && events.iter().any(|event| matches!(event,
                    GuardEvent::ChildStatus(pid, Ok(Some(status))) if *pid == leader && *status == proof.status
                )))
    )) else {
        panic!("the owning pre-delete snapshot is missing: {diagnostic}");
    };
    let Some(deleted) = events
        .iter()
        .position(|event| matches!(event, GuardEvent::Deleted(_)))
    else {
        panic!("the actual deletion is missing: {diagnostic}");
    };
    assert!(
        before_delete < deleted,
        "snapshot after deletion: {diagnostic}"
    );
    let facts = &events[..before_delete];
    assert!(
        facts.iter().any(|event| matches!(event,
            GuardEvent::SignalOutcome(pid, Some(Ok(_))) if *pid == leader
        )),
        "signal outcome missing before deletion: {diagnostic}"
    );
    assert!(
        facts.iter().any(|event| matches!(event,
            GuardEvent::ChildStatus(pid, Ok(Some(_))) if *pid == leader
        )),
        "kernel child status missing before deletion: {diagnostic}"
    );
    assert!(
        facts.iter().any(|event| matches!(event,
            GuardEvent::GroupProbe(fact) if fact.pgid == leader
                && fact.source == "libc::kill(-pgid, 0)" && fact.returned == Some(-1)
                && fact.errno == Some(libc::ESRCH) && fact.absent == Ok(true)
        )),
        "typed kernel absence missing before deletion: {diagnostic}"
    );
}

fn descendant_diagnostic(d: &Descendant) -> String {
    // These observations cannot distinguish a reused numeric PID from the original creation.
    format!("leader={} ack={:?} before={:?} leader_before={:?} grandchild_after={:?} leader_after={:?} root_removed={:?}; raw-pid birth precision cannot prove identity continuity; events={}; released={} finish={:?}",
        d.leader, d.ack, d.before, d.leader_before, d.grandchild_after, d.leader_after, d.root_removed,
        format!("{:?}", d.events).chars().take(3000).collect::<String>(), d.released, d.finish.diagnostic)
        .chars().take(5000).collect()
}

fn guard_descendant_formatter_names_all_false_predicates_and_bounds_unknown_fields() {
    // Synthetic evidence tests the actual formatter without teaching teardown to delete around a live escapee.
    let d = Descendant {
        unwind: false,
        leader: 17,
        ready: false,
        ack: Err("missing".to_string()),
        before: Seen::Live {
            ppid: 2,
            pgid: 3,
            stat: "S".to_string(),
            birth: "unknown".to_string(),
        },
        leader_before: Seen::Unknown("missing".to_string()),
        grandchild_after: Seen::Live {
            ppid: 2,
            pgid: 3,
            stat: "S".to_string(),
            birth: "unknown".to_string(),
        },
        leader_after: Seen::Unknown("x".repeat(10000)),
        root_removed: Err("io".to_string()),
        unwound: true,
        events: Vec::new(),
        released: true,
        finish: GuardReport {
            events: Vec::new(),
            diagnostic: None,
        },
    };
    let failed = failed_predicates(&d);
    for name in [
        "ready=",
        "owned_group=",
        "grandchild_gone=",
        "leader_gone=",
        "root_removed=",
        "exit_before_delete=",
        "unwound=",
    ] {
        assert!(
            failed.iter().any(|f| f.starts_with(name)),
            "{name}: {failed:?}"
        );
    }
    assert_eq!(failed.len(), 7, "{failed:?}");
    assert!(failed.iter().all(|f| f.len() <= 200), "{failed:?}");
    assert!(descendant_diagnostic(&d).len() <= 5000);
}

fn reap_leader(root: &Path, leader: u32) -> bool {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let Some(process) = fixtures.get_mut(root).and_then(|fixture| {
        fixture
            .processes
            .iter_mut()
            .find(|p| p.child.id() == leader)
    }) else {
        return false;
    };
    if process.status.is_none() {
        process.status = process.child.try_wait().ok().flatten();
    }
    process.status.is_some()
}

/// Attempts release through the owned file and bounded settlement on drop, even after an assertion fails.
/// A failed write or unproved teardown can still leave the child or retained root; cleanup success is not guaranteed.
struct OwnedRelease {
    release: PathBuf,
    root: PathBuf,
}

impl Drop for OwnedRelease {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.release, b"");
        settle(&self.root);
    }
}

fn guard_leader_reaped_while_child_live_retains_root_until_owned_release() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let release = TestDir::new("guard-reaped-leader-release");
    let root = TestDir::new("guard-reaped-leader");
    let path = root.path.clone();
    let ack = path.join("child.pid");
    let release_file = release.path.join("release");
    let leader = spawn_detached(
        &path,
        &[
            "sh",
            "-c",
            LEADER_EXIT,
            "leader",
            ack.to_str().unwrap(),
            release_file.to_str().unwrap(),
            CHILD_HOLD,
        ],
        &guard_env(),
    );
    let _owned = OwnedRelease {
        release: release_file.clone(),
        root: path.clone(),
    };
    assert!(
        wait_until(3, || read_ack(&ack).is_ok()),
        "the child did not acknowledge its pid"
    );
    let child = read_ack(&ack).expect("the acknowledged child pid");
    assert!(
        wait_until(3, || reap_leader(&path, leader)),
        "the leader did not exit"
    );
    let child_before = observe(&path, child, phase_deadline());
    let child_live_before = matches!(child_before, Seen::Live { .. });
    // The group stays present while the child holds it, so the scripted point past the deadline ends observation.
    let mut script = probe_then_expired(&path, GuardObservationProbe::RealKernel);
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let kept = path.exists();
    let child_after = observe(&path, child, phase_deadline());
    let child_live_after = matches!(child_after, Seen::Live { .. });
    std::fs::write(&release_file, b"").expect("the owned release file is written");
    let deadline = phase_deadline();
    let child_exited = wait_until(5, || {
        matches!(observe(&path, child, deadline), Seen::Gone(_))
    });
    let finish = settle(&path);
    assert!(child_live_before, "the child was not live before teardown");
    assert!(
        report.diagnostic.as_deref().is_some_and(|why| {
            why.contains(&path.display().to_string())
                && why.contains(&leader.to_string())
                && why.contains("exit is unproved")
        }),
        "{report:?}"
    );
    assert!(
        !report.events.iter().any(|e| matches!(
            e,
            GuardEvent::Signal(_)
                | GuardEvent::GroupExited(_)
                | GuardEvent::ExitProved(_)
                | GuardEvent::Deleted(_)
        )),
        "{:?}",
        report.events
    );
    assert!(
        kept && child_live_after,
        "a retained root or its live child was released: {report:?}"
    );
    assert!(
        child_exited && finish.diagnostic.is_none() && !path.exists(),
        "the owned release did not finish teardown: {finish:?}"
    );
}

fn guard_probe_none_status_is_unknown_not_absence() {
    assert!(guard_probe_classify(None).is_err());
}

fn guard_probe_only_esrch_proves_absence() {
    assert_eq!(guard_probe_classify(Some(libc::ESRCH)), Ok(true));
}

fn guard_probe_eperm_eio_and_non_errno_values_are_unknown() {
    for errno in [Some(libc::EPERM), Some(libc::EIO), Some(0), Some(-1)] {
        assert!(
            guard_probe_classify(errno).is_err(),
            "errno {errno:?} was read as a verdict"
        );
    }
}

fn guard_probe_group_rejects_pids_that_cannot_name_a_group() {
    for pgid in [0, 1, u32::MAX, 2_147_483_648] {
        assert!(
            guard_probe_group_absent(pgid).is_err(),
            "pgid {pgid} reached the kernel"
        );
    }
}

fn guard_probe_group_is_present_while_a_member_lives_and_absent_once_reaped() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-probe-group");
    let path = root.path.clone();
    let leader = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let present = guard_probe_group_absent(leader);
    let report = guard_replay(&path, GuardSignal::Kill, &[]);
    let absent = guard_probe_group_absent(leader);
    settle(&path);
    assert_eq!(present, Ok(false), "a live group was read as absent");
    assert!(report.diagnostic.is_none(), "{report:?}");
    assert_eq!(absent, Ok(true), "a reaped group was not read as absent");
}

fn guard_completed_proof_survives_observation_only_teardown_without_new_numeric_probes() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-completed-proof");
    let path = root.path.clone();
    let leader = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let observed = guard_teardown(&path, false);
    let (pending, completed) = {
        let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let fixture = fixtures.get(&path).unwrap();
        (fixture.processes.len(), fixture.completed.clone())
    };
    let kept = root_absent(&path);
    // Any renewed group observation would now fail: a completed numeric identity must not be consulted again.
    let mut script =
        probe_then_expired(&path, GuardObservationProbe::InjectedError(Some(libc::EIO)));
    let removed = guard_teardown_with(&path, true, Some(&mut script));
    let finish = settle(&path);
    assert!(observed.diagnostic.is_none(), "{observed:?}");
    assert_eq!(
        kept,
        Ok(false),
        "observation-only teardown removed the root"
    );
    assert_eq!(pending, 0, "a completed Child remained a pending handle");
    assert_eq!(completed.len(), 1, "{completed:?}");
    assert_eq!(completed[0].pid, leader);
    assert_eq!(completed[0].expected, leader);
    assert_eq!(completed[0].group.errno, Some(libc::ESRCH));
    assert!(removed.diagnostic.is_none(), "{removed:?}");
    assert_eq!(
        &removed.events[..observed.events.len()],
        observed.events.as_slice()
    );
    assert!(
        removed.events[observed.events.len()..]
            .iter()
            .all(|event| matches!(event, GuardEvent::PreDelete(_, _) | GuardEvent::Deleted(_))),
        "completed identity was re-observed: {removed:?}"
    );
    assert!(
        removed.events.iter().any(|event| matches!(event,
            GuardEvent::PreDelete(_, proof) if proof == &completed
        )),
        "completed evidence missing at deletion: {removed:?}"
    );
    assert!(
        finish.diagnostic.is_none() && root_absent(&path) == Ok(true),
        "{finish:?}"
    );
}

fn guard_completed_proof_survives_later_observation_and_deletion_failures() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-proof-retention");
    let path = root.path.clone();
    let first = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let first_stop = guard_teardown(&path, false);
    assert!(first_stop.diagnostic.is_none(), "{first_stop:?}");
    let second = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let mut script =
        probe_then_expired(&path, GuardObservationProbe::InjectedError(Some(libc::EIO)));
    let unproved = guard_teardown_with(&path, true, Some(&mut script));
    let after_observation_failure = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&path)
        .unwrap()
        .completed
        .clone();
    let kept_after_observation = root_absent(&path);
    let recovered = guard_teardown(&path, false);
    assert!(recovered.diagnostic.is_none(), "{recovered:?}");
    let before_delete = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&path)
        .unwrap()
        .completed
        .clone();
    // All children are already proved stopped. A regular file makes remove_dir_all fail without permissions tricks.
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, b"owned deletion-failure fixture").unwrap();
    let failed_delete = guard_teardown(&path, true);
    let after_delete_failure = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&path)
        .unwrap()
        .completed
        .clone();
    let kept_after_delete = std::fs::read(&path);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let finish = settle(&path);
    assert!(unproved.diagnostic.is_some(), "{unproved:?}");
    assert_eq!(kept_after_observation, Ok(false));
    assert_eq!(
        after_observation_failure.len(),
        1,
        "{after_observation_failure:?}"
    );
    assert_eq!(after_observation_failure[0].pid, first);
    assert_eq!(before_delete.len(), 2, "{before_delete:?}");
    assert_eq!(before_delete[0], after_observation_failure[0]);
    assert_eq!(before_delete[1].pid, second);
    assert!(failed_delete.diagnostic.is_some(), "{failed_delete:?}");
    assert_eq!(
        kept_after_delete.unwrap(),
        b"owned deletion-failure fixture"
    );
    assert_eq!(after_delete_failure, before_delete);
    assert!(
        failed_delete.events.iter().any(|event| matches!(event,
            GuardEvent::PreDelete(_, proof) if proof == &before_delete
        )),
        "{failed_delete:?}"
    );
    assert_eq!(
        &finish.events[..failed_delete.events.len()],
        failed_delete.events.as_slice()
    );
    assert!(
        finish.events[failed_delete.events.len()..]
            .iter()
            .all(|event| matches!(event, GuardEvent::PreDelete(_, _) | GuardEvent::Deleted(_))),
        "completed identities were re-observed: {finish:?}"
    );
    assert!(
        finish.diagnostic.is_none() && root_absent(&path) == Ok(true),
        "{finish:?}"
    );
}

fn guard_unknown_probe_status_retains_the_folder_and_its_child() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    unknown_probe_retains_the_folder(None);
}

fn guard_unknown_probe_errno_retains_the_folder_and_its_child() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    unknown_probe_retains_the_folder(Some(libc::EIO));
}

fn unknown_probe_retains_the_folder(errno: Option<i32>) {
    let root = TestDir::new("guard-probe-unknown");
    let path = root.path.clone();
    spawn_detached(&path, &["sleep", "300"], &guard_env());
    // A fresh fixture already has the Kill signal and no unowned pids, the setup guard_replay would apply.
    let mut script =
        probe_then_expired(&path, GuardObservationProbe::InjectedError(errno));
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let kept = path.exists();
    let finish = settle(&path);
    assert!(kept, "an unknown probe deleted the folder: {report:?}");
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::ExitProved(_) | GuardEvent::Deleted(_))),
        "{:?}",
        report.events
    );
    assert!(
        report
            .diagnostic
            .as_deref()
            .is_some_and(|why| why.contains(&path.display().to_string())),
        "an unknown probe retained without a path diagnostic: {report:?}"
    );
    assert!(
        report.events.iter().any(|event| matches!(event,
            GuardEvent::GroupProbe(fact) if fact.source == "fixture injection"
                && fact.errno == errno && fact.absent.is_err()
        )),
        "unknown probe facts missing: {report:?}"
    );
    assert_eq!(
        finish
            .events
            .iter()
            .filter(|e| matches!(e, GuardEvent::Signal(_)))
            .count(),
        1,
        "a reaped numeric identity was signalled again: {finish:?}"
    );
    assert!(
        finish.diagnostic.is_none() && root_absent(&path) == Ok(true),
        "the retained folder was not released after the probe recovered: {finish:?}"
    );
}

fn guard_real_descendant_exit_is_observed_before_normal_sandbox_deletion() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    guard_descendant_exit_before_delete(false);
}

fn guard_real_descendant_exit_is_observed_before_unwind_sandbox_deletion() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    guard_descendant_exit_before_delete(true);
}

fn guard_a_claimed_success_retains_live_resources_and_returns_a_path_diagnostic() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-unproved-return");
    let path = root.path.clone();
    let pid = spawn_detached(&path, &["sleep", "300"], &guard_env());
    let report = guard_replay(&path, GuardSignal::ClaimSuccess, &[]);
    let kept = path.exists();
    let alive = is_alive(pid);
    guard_force_stop(&path);
    assert!(
        kept && alive,
        "a claimed success released live resources: {report:?}"
    );
    let why = report
        .diagnostic
        .expect("failed observation must report retention");
    assert!(
        why.contains(&path.display().to_string())
            && why.contains(&pid.to_string())
            && why.contains("exit is unproved"),
        "{why}"
    );
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::ExitProved(_) | GuardEvent::Deleted(_))),
        "{:?}",
        report.events
    );
    assert!(
        !is_alive(pid) && !path.exists(),
        "retained fixture was not eventually released"
    );
}

case_table! {
    guard_first_child_is_stopped_before_its_folder_when_setup_panics,
    guard_first_child_is_stopped_before_its_folder_when_setup_returns_an_error,
    guard_a_failed_second_spawn_keeps_the_first_result_owned,
    guard_teardown_observes_each_exit_before_it_deletes_the_folder,
    guard_an_unproved_stop_during_an_unwind_keeps_the_folder,
    guard_a_live_pid_that_is_not_the_owned_process_is_never_signalled,
    guard_a_tool_named_only_by_a_pid_file_is_never_signalled,
    guard_descendant_formatter_names_all_false_predicates_and_bounds_unknown_fields,
    guard_leader_reaped_while_child_live_retains_root_until_owned_release,
    guard_probe_none_status_is_unknown_not_absence,
    guard_probe_only_esrch_proves_absence,
    guard_probe_eperm_eio_and_non_errno_values_are_unknown,
    guard_probe_group_rejects_pids_that_cannot_name_a_group,
    guard_probe_group_is_present_while_a_member_lives_and_absent_once_reaped,
    guard_completed_proof_survives_observation_only_teardown_without_new_numeric_probes,
    guard_completed_proof_survives_later_observation_and_deletion_failures,
    guard_unknown_probe_status_retains_the_folder_and_its_child,
    guard_unknown_probe_errno_retains_the_folder_and_its_child,
    guard_real_descendant_exit_is_observed_before_normal_sandbox_deletion,
    guard_real_descendant_exit_is_observed_before_unwind_sandbox_deletion,
    guard_a_claimed_success_retains_live_resources_and_returns_a_path_diagnostic,
}
