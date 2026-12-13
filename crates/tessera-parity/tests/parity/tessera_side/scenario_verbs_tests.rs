//! The scenario verbs through tool/tool.sh: `jobs` and `open-dbs [server|builder]` answer from the state dir, a
//! `call` of a neutral tool name reaches Tessera's botlink unchanged, an `index` under PARITY_COLD_BUILD_DELAY_MS runs
//! with it as CCTING_BUILDER_COLD_BUILD_DELAY_MS, and PARITY_IDLE_MS reaches Tessera as CCTING_PROJECT_IDLE_TIMEOUT_MS.
//! Where no call is due, the fake's log must stay empty.
use std::path::Path;

use serde_json::json;

use super::{
    detached_holder, fake_calls, mcp_result, run_adapter, side_dir, side_env, side_path, AdapterRun,
    Leftovers,
};
use crate::test_dir::TestDir;

/// The side env with lsof reachable (macOS keeps it in /usr/sbin) and `extra` appended.
fn env_with(root: &Path, extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut env = side_env(root);
    let path = format!("{}:/usr/sbin:/usr/bin:/bin", std::env::var("PATH").unwrap_or_default());
    env.push(("PATH".to_string(), path));
    env.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    env
}

fn jobs_and_open_dbs_answer_from_the_state_dir() {
    let dir = side_dir("scenario-state");
    dir.write(
        "state/builder.log",
        "2026-11-12T10:00:00.000Z job start cold-build /r/x\n\
         2026-11-12T10:00:01.000Z job end cold-build /r/x ok\n\
         2026-11-12T10:00:03.000Z builder up\n\
         2026-11-12T10:00:04.000Z job end seed /r/wt failed: disk full\n",
    );
    let held: Vec<String> = ["ccting.db", "tessera.db", "other.db", "tessera.db-wal"]
        .iter()
        .map(|name| {
            dir.write(&format!("repo/.ccting/{name}"), "");
            side_path(&dir.path, &format!("repo/.ccting/{name}"))
        })
        .collect();
    let server = detached_holder(&held);
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server] };
    dir.write("state/server.pid", &format!(r#"{{"pid": {server}}}"#));
    let env = env_with(&dir.path, &[]);

    let jobs = run_adapter(&dir.path, &["jobs"], &env);
    let expected_jobs = "start cold-build /r/x\nend cold-build /r/x ok\nend seed /r/wt failed: disk full\n";
    assert_eq!((jobs.code, jobs.stdout.as_str()), (0, expected_jobs), "{jobs:?}");

    let dbs = run_adapter(&dir.path, &["open-dbs"], &env);
    assert_eq!((dbs.code, dbs.stdout.as_str()), (0, format!("{}\n", held[0]).as_str()), "{dbs:?}");
    assert!(fake_calls(&dir.path).is_empty(), "Tessera was called");
}

fn idle_ms_reaches_tessera_only_when_set() {
    for (label, extra, expected) in [
        ("scenario-idle-set", vec![("PARITY_IDLE_MS", "2000")], "2000"),
        ("scenario-idle-unset", vec![], "<unset>"),
    ] {
        let dir = side_dir(label);
        let repo = side_path(&dir.path, "repo");
        let run = run_adapter(&dir.path, &["cli", &repo, "status"], &env_with(&dir.path, &extra));
        assert_eq!(run.code, 0, "{label}: {run:?}");
        let calls = fake_calls(&dir.path);
        assert_eq!(calls.len(), 1, "{label}: {calls:?}");
        assert_eq!(calls[0].idle, expected, "{label}");
    }
}

fn a_call_is_sent_unchanged() {
    let dir = side_dir("scenario-call");
    let repo = side_path(&dir.path, "repo");
    let stale = json!({"projectPath": repo, "fresh": false}).to_string();
    run_adapter(&dir.path, &["call", &repo, "status", &stale], &env_with(&dir.path, &[]));
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["botlink", "call", "status", stale.as_str()]);
}

/// A `call` asking for `fresh: true` reaches botlink with its JSON unchanged and is not skipped (parity-route-served-2,
/// contract 5).
fn a_fresh_call_is_sent_unchanged() {
    let dir = side_dir("scenario-call-fresh");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", &mcp_result("an answer", false));
    let fresh = json!({"projectPath": repo, "fresh": true}).to_string();
    let run = run_adapter(&dir.path, &["call", &repo, "status", &fresh], &env_with(&dir.path, &[]));
    assert_eq!(run.code, 0, "{run:?}");
    assert!(!run.stderr.contains("skipped"), "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["botlink", "call", "status", fresh.as_str()]);
}

/// `index` of the side's repo with `extra` set.
fn index_with(dir: &TestDir, extra: &[(&str, &str)]) -> AdapterRun {
    dir.write("fake/reply.1", "init complete\n");
    let mut env = env_with(&dir.path, extra);
    env.push(("PARITY_READY_TIMEOUT_S".to_string(), "30".to_string()));
    run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env)
}

fn an_index_under_a_cold_build_delay_hands_the_delay_to_tessera() {
    for (label, extra, expected) in [
        ("scenario-delay-set", vec![("PARITY_COLD_BUILD_DELAY_MS", "6000")], "6000"),
        ("scenario-delay-unset", vec![], "<unset>"),
    ] {
        let dir = side_dir(label);
        let run = index_with(&dir, &extra);
        assert_eq!((run.code, run.stdout.as_str()), (0, "init complete\n"), "{label}: {run:?}");
        let calls = fake_calls(&dir.path);
        assert_eq!(calls.len(), 1, "{label}: {calls:?}");
        assert_eq!(calls[0].args, ["init", "-y", "."], "{label}: {calls:?}");
        assert_eq!(calls[0].delay, expected, "{label}: init's CCTING_BUILDER_COLD_BUILD_DELAY_MS");
    }
}

fn open_dbs_names_the_server_or_the_builder_and_refuses_anything_else() {
    let dir = side_dir("scenario-open-dbs-roles");
    let [served, built] = ["served", "built"].map(|repo| {
        dir.write(&format!("{repo}/.ccting/ccting.db"), "");
        side_path(&dir.path, &format!("{repo}/.ccting/ccting.db"))
    });
    let (server, builder) = (detached_holder(&[served.clone()]), detached_holder(&[built.clone()]));
    let _left = Leftovers { root: dir.path.clone(), pids: vec![server, builder] };
    dir.write("state/server.pid", &format!(r#"{{"pid": {server}}}"#));
    dir.write("state/builder.pid", &format!(r#"{{"pid":{builder},"serverPid":{server},"startTime":1}}"#));
    let env = env_with(&dir.path, &[]);
    for (args, expected) in [
        (vec!["open-dbs"], format!("{served}\n")),
        (vec!["open-dbs", "server"], format!("{served}\n")),
        (vec!["open-dbs", "builder"], format!("{built}\n")),
    ] {
        let run = run_adapter(&dir.path, &args, &env);
        assert_eq!((run.code, run.stdout.as_str()), (0, expected.as_str()), "{args:?}: {run:?}");
    }
    let wrong = run_adapter(&dir.path, &["open-dbs", "client"], &env);
    assert_eq!((wrong.code, wrong.stdout.as_str()), (2, ""), "open-dbs client: {wrong:?}");
    assert!(fake_calls(&dir.path).is_empty(), "Tessera was called");
}

case_table! {
    jobs_and_open_dbs_answer_from_the_state_dir,
    idle_ms_reaches_tessera_only_when_set,
    a_call_is_sent_unchanged,
    a_fresh_call_is_sent_unchanged,
    an_index_under_a_cold_build_delay_hands_the_delay_to_tessera,
    open_dbs_names_the_server_or_the_builder_and_refuses_anything_else,
}
