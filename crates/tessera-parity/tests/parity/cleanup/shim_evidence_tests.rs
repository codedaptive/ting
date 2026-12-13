//! Evidence for the `ps` stand-in's invocations, behind the cleanup inspection's transient timeout. A test-only Node
//! startup proxy (fixtures/node_startup_proxy.sh) holds the first lookup before Node starts. The test kills that lookup
//! there, before the held script logs Node entry, and then runs a later lookup. The evidence is `shim/trace.log`, one
//! event per line as `<event> <invocation> [detail]`, written in this order by the stand-in:
//!   `wrapper <n> hold|free`  the `ps` wrapper, before it starts Node or `ps`: the invocation's id and its hold selection
//!   `node <n>`               ps_shim.mjs, at Node entry: held lookups only
//!   `ps-start <n>`           just before the real `ps` runs
//!   `ps-end <n> <ms>`        just after a held lookup's real `ps` returns, with its latency
//! A free lookup execs the real `ps` directly from the wrapper, so it logs no `node` and no `ps-end` line. At most four
//! lines per lookup, none carrying an argument or an environment value. A held lookup starts Node through `node` on the
//! PATH, so the proxy stands in front of it. Under `transient` only the first lookup selects a hold, even when its
//! start was killed before Node entry; under `persistent` every lookup does. Whether a lookup was held or free is
//! read from its `wrapper` line, never inferred from elapsed time.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::test_dir::TestDir;

use super::{
    clean_command, guard_output, guard_spawn, guard_teardown, install_node_proxy, install_ps_shim,
    install_rejecting_node, read_shim_trace, shim_reservations, trace_wrappers, wait_until,
};

/// Two lookups, at most four stage lines each.
const MAX_TRACE_LINES: usize = 8;
// The stop budget is a hang guard: the held path may be slow, and readiness is the event, not elapsed time.
const STARTUP_HANG_GUARD_SECS: u64 = 20;
/// Stage lines carry an event, invocation number and optional hold/free or latency detail, never argv or environment.
const MAX_TRACE_LINE: usize = 80;

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host
fn transient_kill_in_node_startup_does_not_rehold_a_later_lookup() {
    let root = TestDir::new("shim-evidence-transient");
    let (env, ready) = shim_env(&root.path, "transient");
    kill_in_node_startup(&root.path, &env, &ready);
    let second = lookup(&root.path, &env)
        .output()
        .expect("the second lookup runs");
    let trace = read_shim_trace(&root.path);
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        second.status.success(),
        "the second lookup failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(
        holds(&trace),
        1,
        "transient selected {} holds, not one; trace:\n{trace}",
        holds(&trace)
    );
    assert_eq!(
        stage_line(&lines, "wrapper", 2),
        Some("wrapper 2 free"),
        "the second lookup was not selected as free; trace:\n{trace}"
    );
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host
fn persistent_holds_every_lookup_after_a_killed_start() {
    let root = TestDir::new("shim-evidence-persistent");
    let (env, ready) = shim_env(&root.path, "persistent");
    kill_in_node_startup(&root.path, &env, &ready);
    let second = lookup(&root.path, &env)
        .output()
        .expect("the second lookup runs");
    let trace = read_shim_trace(&root.path);
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        second.status.success(),
        "the second lookup failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(
        stage_line(&lines, "wrapper", 2),
        Some("wrapper 2 hold"),
        "the second lookup was not selected as held; trace:\n{trace}"
    );
    assert_eq!(
        holds(&trace),
        2,
        "persistent selected {} holds, not one per lookup; trace:\n{trace}",
        holds(&trace)
    );
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host
fn stages_name_where_each_lookup_stopped_within_a_bound() {
    let root = TestDir::new("shim-evidence-stages");
    let (env, ready) = shim_env(&root.path, "transient");
    kill_in_node_startup(&root.path, &env, &ready);
    let second = lookup(&root.path, &env)
        .output()
        .expect("the second lookup runs");
    let trace = read_shim_trace(&root.path);
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        second.status.success(),
        "the second lookup failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert!(
        lines.len() <= MAX_TRACE_LINES,
        "the trace has {} lines, over the bound; trace:\n{trace}",
        lines.len()
    );
    assert!(
        lines.iter().all(|line| line.len() <= MAX_TRACE_LINE),
        "a trace line is over {MAX_TRACE_LINE} bytes; trace:\n{trace}"
    );
    assert!(
        stage_line(&lines, "wrapper", 1).is_some_and(|line| line.ends_with(" hold")),
        "the first lookup did not reserve its hold before Node started; trace:\n{trace}"
    );
    assert!(
        ["node", "ps-start", "ps-end"]
            .iter()
            .all(|event| stage_line(&lines, event, 1).is_none()),
        "the first lookup logged a stage after it was killed in Node startup; trace:\n{trace}"
    );
    let order: Option<Vec<usize>> = ["wrapper", "ps-start"]
        .into_iter()
        .map(|event| {
            lines
                .iter()
                .position(|line| stage_of(line) == Some((event, 2)))
        })
        .collect();
    assert!(
        order
            .as_deref()
            .is_some_and(|at| at.windows(2).all(|pair| pair[0] < pair[1])),
        "the second lookup's stages are missing or out of order; trace:\n{trace}"
    );
    assert_eq!(
        stage_line(&lines, "wrapper", 2),
        Some("wrapper 2 free"),
        "the second lookup was not selected as free; trace:\n{trace}"
    );
    assert!(
        ["node", "ps-end"]
            .iter()
            .all(|event| stage_line(&lines, event, 2).is_none()),
        "the free second lookup logged a node or ps-end stage; a free lookup execs the real ps; trace:\n{trace}"
    );
}

/// A free lookup runs the real `ps` directly: its trace names the free selection and the real `ps` start, never Node,
/// and the stand-in prints what the real `ps` prints. The first reservation is preseeded, so this lookup is the second
/// and is free. A rejecting `node` on the PATH fails any lookup that starts Node.
fn free_lookup_execs_the_real_ps_without_starting_node() {
    let root = TestDir::new("shim-evidence-free-direct");
    let base = vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
    ];
    let mut env = install_ps_shim(&root.path, "transient", &base);
    let node_log = install_rejecting_node(&root.path, &mut env);
    fs::create_dir(root.path.join("shim/invocation-1")).unwrap();
    let pid = std::process::id().to_string();
    let real = clean_command("/bin/ps", &base)
        .args(["-p", pid.as_str(), "-o", "lstart="])
        .output()
        .expect("the real ps runs");
    let out = lookup(&root.path, &env)
        .output()
        .expect("the free lookup runs");
    let trace = read_shim_trace(&root.path);
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        out.status.success(),
        "the free lookup failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&real.stdout),
        "the free lookup did not print what the real ps prints; trace:\n{trace}"
    );
    assert!(
        !node_log.exists(),
        "the free lookup started Node; trace:\n{trace}"
    );
    assert_eq!(
        shim_reservations(&root.path),
        vec![1, 2],
        "the free lookup did not reserve the second folder; trace:\n{trace}"
    );
    assert_eq!(
        stage_line(&lines, "wrapper", 2),
        Some("wrapper 2 free"),
        "the free lookup was not selected as free; trace:\n{trace}"
    );
    assert!(
        stage_line(&lines, "ps-start", 2).is_some(),
        "the free lookup did not reach the real ps; trace:\n{trace}"
    );
    assert!(
        ["node", "ps-end"]
            .iter()
            .all(|event| stage_line(&lines, event, 2).is_none()),
        "the free lookup logged a node or ps-end stage; trace:\n{trace}"
    );
}

/// The stand-in's environment for `mode`, with the Node startup proxy first on its PATH. Returns the proxy's readiness file.
fn shim_env(root: &Path, mode: &str) -> (Vec<(String, String)>, PathBuf) {
    let base = vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
    ];
    let mut env = install_ps_shim(root, mode, &base);
    let ready = install_node_proxy(root, &mut env);
    (env, ready)
}

/// One `ps` lookup through the stand-in, for this test's own pid and the `lstart` field.
fn lookup(root: &Path, env: &[(String, String)]) -> Command {
    let pid = std::process::id().to_string();
    let mut command = clean_command(&root.join("shim/ps").display().to_string(), env);
    command
        .args(["-p", pid.as_str(), "-o", "lstart="])
        .stdin(Stdio::null());
    command
}

/// Starts an owned lookup group and waits for proxy readiness under the 20 s hang guard, before the held script logs Node entry.
/// Whether readiness arrives or times out, attempts teardown and asserts exit proof; failure retains the fixture.
fn kill_in_node_startup(root: &Path, env: &[(String, String)], ready: &Path) {
    guard_spawn(
        root,
        lookup(root, env)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the first lookup starts with creation ownership");
    let reached = wait_until(STARTUP_HANG_GUARD_SECS, || ready.exists());
    let stopped = guard_teardown(root, false);
    assert!(stopped.diagnostic.is_none(), "{stopped:?}");
    assert!(
        reached,
        "the first held lookup never reached the Node startup proxy (before Node) within the 20 s hang guard; trace:\n{}",
        read_shim_trace(root)
    );
}

/// How many invocations selected an intentional hold.
fn holds(trace: &str) -> usize {
    trace
        .lines()
        .filter(|line| line.starts_with("wrapper ") && line.ends_with(" hold"))
        .count()
}

/// The first trace line that names `event` for invocation `n`.
fn stage_line<'a>(lines: &[&'a str], event: &str, n: u32) -> Option<&'a str> {
    lines
        .iter()
        .copied()
        .find(|line| stage_of(line) == Some((event, n)))
}

/// The event and invocation number a trace line names, when it names both.
fn stage_of(line: &str) -> Option<(&str, u32)> {
    let mut words = line.split_whitespace();
    let event = words.next()?;
    Some((event, words.next()?.parse().ok()?))
}

/// The wrapper's absolute external `mkdir` path, replaced by the cost test to count allocation attempts.
const EXTERNAL_MKDIR: &str = "/bin/mkdir";
/// Reservations already on disk before the one allocation the cost test makes.
const KNOWN_RESERVATIONS: u32 = 12;
/// Lookups that race for reservation slots in one stand-in folder.
const RACING_LOOKUPS: u32 = 6;

/// Cost regression, deterministic and not timed: with twelve reservations on disk, one new allocation must make one
/// external `mkdir` call (the one that creates the thirteenth folder), not one per occupied slot before it. The copy of
/// the wrapper names every external `mkdir` through a counting stand-in that delegates to the real one, so the count is
/// of actual invocations.
fn new_allocation_past_known_reservations_makes_one_external_mkdir_call() {
    let root = TestDir::new("shim-evidence-cost");
    let counter = install_counter(&root.path);
    let source = include_str!("fixtures/ps_wrapper.sh");
    assert!(
        source.contains(EXTERNAL_MKDIR),
        "the wrapper makes no {EXTERNAL_MKDIR} call to count"
    );
    let counted = source.replace(EXTERNAL_MKDIR, &format!("'{}'", counter.display()));
    let mut env = install_wrapper(&root.path, &counted);
    let log = root.path.join("counted/calls.log");
    env.push(("PS_COUNT_LOG".to_string(), log.display().to_string()));
    for n in 1..=KNOWN_RESERVATIONS {
        fs::create_dir(root.path.join(format!("shim/invocation-{n}"))).unwrap();
    }
    let out = clean_command(&root.path.join("shim/ps").display().to_string(), &env)
        .args(["-p", "1", "-o", "lstart="])
        .output()
        .expect("the wrapper runs");
    let calls: Vec<String> = fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    let next = format!("invocation-{}", KNOWN_RESERVATIONS + 1);
    assert!(
        out.status.success(),
        "the wrapper failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        root.path.join("shim").join(&next).is_dir(),
        "the allocation did not create {next}"
    );
    assert_eq!(
        calls.len(),
        1,
        "one new allocation past {KNOWN_RESERVATIONS} known reservations made {} external mkdir calls, not one:\n{}",
        calls.len(),
        calls.join("\n")
    );
    assert!(
        calls[0].ends_with(&next),
        "the one external mkdir call was for {}, not {next}",
        calls[0]
    );
}

/// Concurrent uniqueness: several lookups race on one stand-in folder. Each takes its own slot, the slots are exactly
/// 1 to n with none lost or repeated, and exactly one invocation (the first) selects the transient hold. Losing a race
/// for a slot is allowed and is not counted.
// slow: each lookup's collection and teardown may wait up to their 60 s fixture hang guard on a starved host
#[test]
fn racing_wrappers_on_one_folder_reserve_unique_slots_and_hold_once() {
    let root = TestDir::new("shim-evidence-racing");
    let env = install_wrapper(&root.path, include_str!("fixtures/ps_wrapper.sh"));
    let ps = root.path.join("shim/ps").display().to_string();
    let children: Vec<u32> = (0..RACING_LOOKUPS)
        .map(|_| {
            guard_spawn(
                &root.path,
                clean_command(&ps, &env)
                    .args(["-p", "1", "-o", "lstart="])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped()),
            )
            .expect("a racing lookup starts with creation ownership")
        })
        .collect();
    let outputs: Vec<Output> = children
        .into_iter()
        .map(|pid| guard_output(&root.path, pid).expect("a racing lookup ends on its own"))
        .collect();
    let trace = read_shim_trace(&root.path);
    for out in &outputs {
        assert!(
            out.status.success(),
            "a racing lookup failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let slots: Vec<u32> = (1..=RACING_LOOKUPS).collect();
    assert_eq!(
        shim_reservations(&root.path),
        slots,
        "the racing lookups did not reserve exactly slots 1 to {RACING_LOOKUPS}; trace:\n{trace}"
    );
    assert_eq!(
        trace_wrappers(&trace),
        slots,
        "each racing lookup must name its own slot once; trace:\n{trace}"
    );
    assert_eq!(
        holds(&trace),
        1,
        "the racing lookups selected {} holds, not one; trace:\n{trace}",
        holds(&trace)
    );
    assert!(
        trace.lines().any(|line| line == "wrapper 1 hold"),
        "the one hold was not on slot 1; trace:\n{trace}"
    );
}

/// A `mkdir` stand-in that appends its arguments to `$PS_COUNT_LOG`, then runs the real `/bin/mkdir` on them.
fn install_counter(root: &Path) -> PathBuf {
    let dir = root.join("counted");
    fs::create_dir_all(&dir).unwrap();
    let counter = dir.join("mkdir");
    write_executable(
        &counter,
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$PS_COUNT_LOG\"\nexec /bin/mkdir \"$@\"\n",
    );
    counter
}

/// Writes `source` as the stand-in `ps` under `root/shim`, with `root/stub/node` on PATH to exit at once for held lookups.
/// This isolates reservation/trace tests from Node startup; free lookups still exec ps. Returns transient-mode settings.
fn install_wrapper(root: &Path, source: &str) -> Vec<(String, String)> {
    let shim = root.join("shim");
    fs::create_dir_all(&shim).unwrap();
    let stub = root.join("stub");
    fs::create_dir_all(&stub).unwrap();
    write_executable(&stub.join("node"), "#!/bin/sh\nexit 0\n");
    write_executable(&shim.join("ps"), source);
    vec![
        ("PATH".to_string(), stub.display().to_string()),
        ("PS_SHIM_DIR".to_string(), shim.display().to_string()),
        ("PS_SHIM_MODE".to_string(), "transient".to_string()),
    ]
}

fn write_executable(path: &Path, body: &str) {
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

case_table! {
    transient_kill_in_node_startup_does_not_rehold_a_later_lookup,
    persistent_holds_every_lookup_after_a_killed_start,
    stages_name_where_each_lookup_stopped_within_a_bound,
    free_lookup_execs_the_real_ps_without_starting_node,
    new_allocation_past_known_reservations_makes_one_external_mkdir_call,
}
