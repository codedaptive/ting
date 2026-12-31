// codechi:test rit
use ::cli_support::test_out::SharedOut;
use super::builder_command;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use std::io::Cursor;

fn env_for(state: &std::path::Path) -> ServeEnv {
    ServeEnv {
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    }
}

fn run(env: &ServeEnv) -> (i32, SharedOut, String) {
    let out = SharedOut::default();
    let mut err = Vec::new();
    let code = builder_command(&[], env, Cursor::new(Vec::new()), out.clone(), &mut err);
    (code, out, String::from_utf8(err).unwrap())
}

#[test]
fn rit_a_closed_stdin_after_ready_exits_zero() {
    let tmp = TempDir::new("builder-cmd-ready");
    let (code, out, err) = run(&env_for(&tmp.join("state")));
    assert_eq!(code, 0, "{err}");
    let lines: Vec<Value> = out
        .text()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines,
        vec![json!({ "op": "ready", "pid": std::process::id() })]
    );
}

#[test]
fn rit_a_state_dir_that_cannot_be_made_exits_two() {
    let tmp = TempDir::new("builder-cmd-file");
    let file = tmp.join("file");
    std::fs::write(&file, "not a folder").unwrap();
    let (code, out, _) = run(&env_for(&file.join("state")));
    assert_eq!(code, 2);
    assert!(out.text().is_empty(), "no ready line: {}", out.text());
}

#[test]
fn a_state_dir_it_cannot_name_exits_one() {
    let env = ServeEnv {
        state_dir: Some("relative/state".to_string()),
        ..ServeEnv::default()
    };
    let (code, out, err) = run(&env);
    assert_eq!(code, 1);
    assert!(
        err.starts_with("error: CCTING_STATE_DIR must be an absolute path"),
        "{err}"
    );
    assert!(out.text().is_empty());
}
