// codechi:test rit
//! `<program> worktree-hook` as Claude Code runs it: the binary in a child process, the payload on stdin.

use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs the hook binary from `cwd` with `payload` on stdin and `env` added; returns (exit code, stdout).
fn hook(payload: &str, cwd: &Path, env: &[(&str, &str)]) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ccting"))
        .arg("worktree-hook")
        .current_dir(cwd)
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ccting");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let out = child.wait_with_output().expect("hook exits");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn validation_sets_project_path_to_the_cwds_root_whatever_git_variables_it_inherits() {
    let _slot = process_slot(false);
    let r = crate::repo::Repo::new("hook");
    let other = crate::repo::Repo::new("hook-other");
    let payload = json!({
        "tool_name": "mcp__ccting__explore",
        "tool_input": {"query": "x", "projectPath": "/elsewhere"},
        "cwd": r.repo().join("src/app"),
    });
    let foreign_tree = other.repo();
    let foreign = foreign_tree.join(".git");
    let env = [
        ("GIT_DIR", foreign.to_str().unwrap()),
        ("GIT_WORK_TREE", foreign_tree.to_str().unwrap()),
    ];
    let (code, out) = hook(&payload.to_string(), &other.repo(), &env);
    assert_eq!(code, 0);
    assert!(out.ends_with('\n') && out.lines().count() == 1, "{out:?}");
    let answer: Value = serde_json::from_str(out.trim_end()).unwrap();
    assert_eq!(
        answer,
        json!({"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
            "updatedInput": {"query": "x", "projectPath": r.repo()},
        }})
    );
}

#[test]
fn validation_every_failure_is_empty_output_and_exit_zero() {
    let _slot = process_slot(false);
    let tmp = std::env::temp_dir();
    for payload in [
        "",
        "{oops",
        r#"{"tool_name":"Bash","tool_input":{},"cwd":"/"}"#,
        r#"{"tool_name":"mcp__ccting__x","tool_input":{},"cwd":"/no/such/dir"}"#,
    ] {
        assert_eq!(hook(payload, &tmp, &[]), (0, String::new()), "{payload}");
    }
}
