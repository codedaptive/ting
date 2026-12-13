//! scenarios/idle-close.sh against the fake adapter: it runs with PARITY_IDLE_MS=20000, and a database counts as closed
//! only when neither the server nor the builder (`open-dbs builder`) holds it. A `date` stand-in on PATH moves the
//! clock 100 s on each `date +%s`, so every `wait_until` makes one probe and its bound passes without a real wait.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::test_dir::TestDir;

use super::scenario_tests::{run_scenario, scenario_env};
use super::{build_sandbox, set_var};

const DATE_SHIM: &str = r#"#!/bin/sh
if [ "${1:-}" = +%s ]; then
  n=$(( $(cat "$FAKE_DIR/clock" 2>/dev/null || echo 100000) + 100 ))
  echo "$n" >"$FAKE_DIR/clock"
  echo "$n"
  exit 0
fi
exec /bin/date "$@"
"#;

/// Puts the jumping `date` first on the run's PATH.
fn install_date_shim(root: &Path, env: &mut Vec<(String, String)>) {
    let shim = root.join("shim");
    fs::create_dir_all(&shim).unwrap();
    fs::write(shim.join("date"), DATE_SHIM).unwrap();
    fs::set_permissions(shim.join("date"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", shim.display(), std::env::var("PATH").unwrap_or_default());
    set_var(env, "PATH", &path);
}

/// The idle-close transcript's three verdict lines, with the fake's builder holding the database or not.
fn idle_close_verdicts(label: &str, builder_holds: bool) -> (Vec<String>, String) {
    let root = TestDir::new(label);
    let commit = build_sandbox(&root.path, &["idle-close"]);
    let mut env = scenario_env(&root.path, &commit, "idle-close");
    install_date_shim(&root.path, &mut env);
    if builder_holds {
        set_var(&mut env, "FAKE_BUILDER_HOLDS", "1");
    }
    let (run, _dir) = run_scenario(&root.path, "idle-close", &env);
    assert_eq!(run.code, 0, "{label}: the scenario failed: {}", run.stderr);
    let verdicts = run.stdout.lines().filter(|line| line.starts_with("database ")).map(str::to_string).collect();
    let idle = fs::read_to_string(root.path.join("idle.log")).unwrap_or_default();
    (verdicts, idle)
}

fn idle_close_counts_a_database_the_builder_still_holds_as_open() {
    let (verdicts, idle) = idle_close_verdicts("cleanup-idle-builder-holds", true);
    assert_eq!(
        verdicts,
        [
            "database open after the call: yes",
            "database closed (server and builder) within 60 s: no",
            "database open again: yes",
        ]
    );
    assert_eq!(idle, "20000\n20000\n20000\n", "each call (two searches, the core callees step) ran with PARITY_IDLE_MS=20000");
}

fn idle_close_counts_a_database_neither_holds_as_closed() {
    let (verdicts, idle) = idle_close_verdicts("cleanup-idle-builder-free", false);
    assert_eq!(
        verdicts,
        [
            "database open after the call: yes",
            "database closed (server and builder) within 60 s: yes",
            "database open again: yes",
        ]
    );
    assert_eq!(idle, "20000\n20000\n20000\n", "each call (two searches, the core callees step) ran with PARITY_IDLE_MS=20000");
}

case_table! {
    idle_close_counts_a_database_the_builder_still_holds_as_open,
    idle_close_counts_a_database_neither_holds_as_closed,
}
