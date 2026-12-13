//! Every Tessera child the adapter starts carries CCTING_BUILDER_EXIT_GRACE_MS=0. The builder reads it once at
//! its start (crates/builder-process/src/builder_process/builder_process_options_new.rs:73) and inherits the env of
//! the call that started the server, so a grace set only on `stop` would come too late: a `cli status` call and stop's
//! `daemon --stop` must both carry it.
use super::{detached_sleep, fake_calls, run_adapter, side_dir, side_env, side_path, Leftovers};

fn a_cli_call_carries_a_zero_builder_exit_grace() {
    let dir = side_dir("grace-cli");
    let repo = side_path(&dir.path, "repo");
    let run = run_adapter(&dir.path, &["cli", &repo, "status"], &side_env(&dir.path));
    assert_eq!(run.code, 0, "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["status"]);
    assert_eq!(calls[0].grace, "0", "cli status's CCTING_BUILDER_EXIT_GRACE_MS");
}

fn stop_runs_daemon_stop_with_a_zero_builder_exit_grace() {
    let dir = side_dir("grace-stop");
    let (server, builder) = (detached_sleep(), detached_sleep());
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server, builder] };
    dir.write("state/server.pid", &format!(r#"{{"pid":{server}}}"#));
    dir.write("state/builder.pid", &format!(r#"{{"pid":{builder},"serverPid":{server},"startTime":1}}"#));
    dir.write("fake/stop.sh", &format!("kill {server} {builder}\n"));
    let mut env = side_env(&dir.path);
    // The production budget, as a hang guard only: the proof is the fake's log, not the clock.
    env.push(("PARITY_STOP_TIMEOUT_S".to_string(), "20".to_string()));
    let run = run_adapter(&dir.path, &["stop"], &env);
    assert_eq!(run.code, 0, "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "one daemon --stop: {calls:?}");
    assert_eq!(calls[0].args, ["daemon", "--stop"]);
    assert_eq!(calls[0].grace, "0", "daemon --stop's CCTING_BUILDER_EXIT_GRACE_MS");
}

case_table! {
    a_cli_call_carries_a_zero_builder_exit_grace,
    stop_runs_daemon_stop_with_a_zero_builder_exit_grace,
}
