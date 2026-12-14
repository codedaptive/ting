//! Run the stop with a logical clock and a process table isolated from the host.
use crate::test_dir::TestDir;
use super::install_stop::install_stop;
use super::clean_command;
use serde_json::{json, Value};
use std::fs;

pub(super) struct Stop {
    pub stderr: String,
    pub facts: Value,
}

pub(super) fn stop(options: Value, code: i32, signals: Value, live: Value) -> Stop {
    let root = TestDir::new("stop-table");
    let dir = &root.path;
    let tool = install_stop(dir);
    let state = dir.join("state");
    fs::create_dir(&state).unwrap();
    fs::create_dir(dir.join("home")).unwrap();
    for (role, pid) in [("server", 101), ("builder", 102)] {
        fs::write(state.join(format!("{role}.pid")), json!({"pid": pid}).to_string()).unwrap();
    }
    for role in ["server", "builder"] {
        if let Some(text) = options["pidText"][role].as_str() {
            fs::write(state.join(format!("{role}.pid")), text).unwrap();
        }
    }
    if let Some(name) = options["stateFile"].as_str() {
        fs::write(dir.join(name), "not a directory").unwrap();
    }
    if options["linkedPid"] == true || options["pidText"]["builder"].is_string() {
        // Make the builder the first PID inspection.
        fs::remove_file(state.join("server.pid")).unwrap();
    }
    if options["linkedPid"] == true {
        let link = state.join("builder.pid");
        let target = dir.join("elsewhere.pid");
        fs::rename(&link, &target).unwrap();
        std::os::unix::fs::symlink(target, link).unwrap();
    }
    let clock = dir.join("clock.mjs");
    fs::write(&clock, include_str!("fixtures/stop_table.mjs")).unwrap();
    fs::write(dir.join("table.mjs"), parity_process_fake::TABLE).unwrap();
    let run = clean_command("node", &super::guard_env())
        .arg(tool.join("stop_owned.mjs"))
        .arg("--test-clock").arg(clock)
        .env("PARITY_FORK", dir.join("fork"))
        .env("PARITY_STATE", dir.join(options["stateFile"].as_str().unwrap_or("state")))
        .env("PARITY_HOME", dir.join("home"))
        .env("TABLE_OPTIONS", options.to_string())
        .output().unwrap();
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert_eq!(run.status.code(), Some(code), "{options}: {stderr}");
    let facts: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| panic!("{e}: {stderr}"));
    assert_eq!(facts["signals"], signals, "{options}");
    assert_eq!(facts["live"], live, "{options}");
    Stop { stderr, facts }
}

pub(super) fn rejected(options: Value) -> Stop {
    stop(options, 1, json!([]), json!([101, 102]))
}

pub(super) fn stopped(options: Value) -> Stop {
    stop(options, 0, json!([[101, "SIGTERM"], [102, "SIGTERM"]]), json!([]))
}
