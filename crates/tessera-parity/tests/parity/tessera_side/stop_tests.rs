//! Unit 1 behaviour 7: `stop` reads server.pid / builder.pid in PARITY_STATE (Tessera's JSON lock records). For
//! valid, present pids it runs `daemon --stop` and polls under one bound, PARITY_STOP_TIMEOUT_S. The live
//! processes are detached sleeps (not this test's children), killed by `Leftovers` whatever the outcome.
use super::{
    alive, detached_sleep, fake_calls, run_adapter, side_dir, side_env, side_path, AdapterRun,
    Leftovers,
};
use crate::test_dir::TestDir;

fn server_pid(dir: &TestDir, pid: u32) {
    let state = side_path(&dir.path, "state");
    dir.write(
        "state/server.pid",
        &format!(
            r#"{{"pid":{pid},"version":"0.1.0","socketPath":"{state}/server.sock","startedAt":"2026-11-04T00:00:00Z","stateDir":"{state}","stateId":"s1"}}"#
        ),
    );
}

/// `stop` under an injected bound of `bound_s` seconds.
fn stop_within(dir: &TestDir, bound_s: &str) -> AdapterRun {
    let mut env = side_env(&dir.path);
    env.push(("PARITY_STOP_TIMEOUT_S".to_string(), bound_s.to_string()));
    run_adapter(&dir.path, &["stop"], &env)
}

/// `stop` under a 1 s bound for no-call and fail-closed cases.
fn stop(dir: &TestDir) -> AdapterRun {
    stop_within(dir, "1")
}

fn assert_one_daemon_stop(dir: &TestDir) {
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "one daemon --stop: {calls:?}");
    assert_eq!(calls[0].args, ["daemon", "--stop"]);
    assert_eq!(calls[0].home, side_path(&dir.path, "home"));
    assert_eq!(calls[0].state, side_path(&dir.path, "state"));
}

/// Retry in fresh fixtures until the fake supplies the scenario's evidence, not merely until time passes.
fn stop_until_reached(
    label: &str,
    setup: impl Fn(&TestDir, usize),
    reached: impl Fn(&TestDir, &AdapterRun, u32) -> bool,
) -> usize {
    // These bounds allow a loaded host to schedule the fake; their 15 s sum is only a hang guard.
    for (attempt, bound) in [1, 2, 4, 8].into_iter().enumerate() {
        let dir = side_dir(&format!("{label}-{bound}"));
        let server = detached_sleep();
        let _left = Leftovers { root: dir.path.clone(), pids: vec![server] };
        server_pid(&dir, server);
        setup(&dir, attempt);
        let run = stop_within(&dir, &bound.to_string());
        assert_eq!(run.code, 1, "{run:?}");
        assert!(run.stderr.contains(&server.to_string()), "stderr names {server}: {run:?}");
        assert!(alive(server), "the adapter sends no signal of its own");
        let calls = fake_calls(&dir.path);
        assert!(calls.len() <= 1, "at most one daemon --stop: {calls:?}");
        for call in &calls {
            assert_eq!(call.args, ["daemon", "--stop"]);
            assert_eq!(call.home, side_path(&dir.path, "home"));
            assert_eq!(call.state, side_path(&dir.path, "state"));
        }
        if reached(&dir, &run, bound) {
            assert_one_daemon_stop(&dir);
            return attempt;
        }
    }
    panic!("{label}: fake never reached the scenario within 15 s of bounds (hang guard)");
}

/// Return false if the hung stop's pid evidence is missing or cannot be parsed.
fn hung_stop_ended(dir: &TestDir, run: &AdapterRun, bound_s: u32) -> bool {
    let Ok(hung) = std::fs::read_to_string(dir.path.join("fake/stop_pid"))
        .unwrap_or_default()
        .trim()
        .parse::<u32>()
    else {
        return false;
    };
    let timeout_s = run.stderr.lines()
        .find_map(|line| line.strip_prefix("tessera: daemon --stop timed out after ")?.strip_suffix(" s"))
        .expect("hung stop must report its timeout")
        .parse::<f64>()
        .expect("hung stop timeout must be numeric");
    assert!(
        timeout_s > 0.0 && timeout_s <= f64::from(bound_s),
        "child timeout {timeout_s} s must be positive and within attempt bound {bound_s} s: {run:?}",
    );
    // Allow up to 5 s to observe exit after the timeout diagnostic; the pid identifies the hung stop.
    let gone = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        !alive(hung)
    });
    assert!(gone, "the hung daemon --stop ({hung}) was killed at the bound");
    true
}

fn stop_without_pid_files_exits_0_without_a_call() {
    let dir = side_dir("stop-none");
    let run = stop(&dir);
    assert_eq!(run.code, 0, "{run:?}");
    assert!(fake_calls(&dir.path).is_empty(), "nothing to stop, nothing run");
}

fn stop_succeeds_when_daemon_stop_ends_server_and_builder() {
    let dir = side_dir("stop-ends");
    let (server, builder) = (detached_sleep(), detached_sleep());
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server, builder] };
    server_pid(&dir, server);
    dir.write(
        "state/builder.pid",
        &format!(r#"{{"pid":{builder},"serverPid":{server},"startTime":1762214400000}}"#),
    );
    dir.write("fake/stop.sh", &format!("kill {server} {builder}\n"));
    // The production budget, as a hang guard only: success is proved by the evidence below, not by the clock.
    let run = stop_within(&dir, "20");
    assert_eq!(run.code, 0, "{run:?}");
    assert_one_daemon_stop(&dir);
    assert!(!alive(server) && !alive(builder), "both gone");
}

fn stop_names_a_survivor_after_the_bound() {
    stop_until_reached("stop-survivor", |_, _| {}, |dir, _, _| fake_calls(&dir.path).len() == 1);
}

fn stop_names_a_survivor_after_a_starved_first_try() {
    let attempt = stop_until_reached(
        "stop-survivor-starved",
        |dir, attempt| {
            if attempt == 0 {
                dir.write("fake/hold.1", "");
            }
        },
        |dir, _, _| fake_calls(&dir.path).len() == 1,
    );
    assert!(attempt > 0, "the starved first attempt must be inconclusive");
}

fn stop_fails_closed_on_a_malformed_server_pid() {
    let dir = side_dir("stop-malformed");
    dir.write("state/server.pid", "not json");
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
}

fn stop_fails_closed_on_a_builder_pid_without_a_numeric_pid() {
    let dir = side_dir("stop-nopid");
    dir.write("state/builder.pid", r#"{"pid":"abc","serverPid":1,"startTime":1}"#);
    let run = stop(&dir);
    assert_eq!(run.code, 1, "{run:?}");
}

fn stop_ends_a_hung_daemon_stop_after_a_starved_first_try() {
    let attempt = stop_until_reached(
        "stop-hang-starved",
        |dir, attempt| {
            dir.write("fake/stop.sh", "echo $$ > \"$d/stop_pid\"\nexec sleep 300\n");
            if attempt == 0 {
                dir.write("fake/hold.1", "");
            }
        },
        hung_stop_ended,
    );
    assert!(attempt > 0, "the starved first attempt must be inconclusive");
}

fn stop_ends_a_hung_daemon_stop_at_the_bound() {
    stop_until_reached(
        "stop-hang",
        |dir, _| dir.write("fake/stop.sh", "echo $$ > \"$d/stop_pid\"\nexec sleep 300\n"),
        hung_stop_ended,
    );
}

case_table! {
    stop_without_pid_files_exits_0_without_a_call,
    stop_succeeds_when_daemon_stop_ends_server_and_builder,
    stop_names_a_survivor_after_the_bound,
    stop_names_a_survivor_after_a_starved_first_try,
    stop_fails_closed_on_a_malformed_server_pid,
    stop_fails_closed_on_a_builder_pid_without_a_numeric_pid,
    stop_ends_a_hung_daemon_stop_after_a_starved_first_try,
    stop_ends_a_hung_daemon_stop_at_the_bound,
}
