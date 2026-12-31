// codechi:test rit
#![cfg(unix)]

use super::decide_hook_output;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// A PreToolUse payload with the fields the hook reads plus common ones it ignores. A null value stands for a
/// missing field and is left out.
fn payload(cwd: Value, tool_name: &str, tool_input: Value) -> String {
    let mut p = json!({
        "session_id": "sess-worktree-hook",
        "hook_event_name": "PreToolUse",
        "tool_name": tool_name,
        "tool_use_id": "toolu_worktree_hook",
    });
    let obj = p.as_object_mut().unwrap();
    if !cwd.is_null() {
        obj.insert("cwd".into(), cwd);
    }
    if !tool_input.is_null() {
        obj.insert("tool_input".into(), tool_input);
    }
    p.to_string()
}

fn at(dir: &Path) -> Value {
    json!(dir.to_str().unwrap())
}

fn expect_allow(out: Option<String>, updated_input: Value) {
    let line = out.expect("an answer");
    assert!(!line.contains('\n'), "one line: {line}");
    let got: Value = serde_json::from_str(&line).expect("JSON");
    let want = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": updated_input}});
    assert_eq!(got, want);
}

struct Fixture {
    _tmp: TempDir,
    repo: PathBuf,
    wt: PathBuf,
    link: PathBuf,
    plain: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let tmp = TempDir::new(tag);
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let link = tmp.join("repo-link");
    std::os::unix::fs::symlink(&repo, &link).unwrap();
    let plain = tmp.join("plain");
    std::fs::create_dir(&plain).unwrap();
    Fixture {
        _tmp: tmp,
        repo,
        wt,
        link,
        plain,
    }
}

#[test]
fn a_ccting_call_in_a_checkout_gets_project_path_pinned_to_the_root() {
    let f = fixture("hook-pin");
    let root = f.repo.to_str().unwrap();
    let input = json!({"query": "Foo bar", "projectPath": "/wrong/place", "limit": 5, "nested": {"a": [1, 2]}, "flag": true});
    let mut want = input.clone();
    want["projectPath"] = json!(root);
    expect_allow(
        decide_hook_output(&payload(
            at(&f.repo),
            "mcp__ccting__explore",
            input,
        )),
        want,
    );
    expect_allow(
        decide_hook_output(&payload(
            at(&f.repo.join("src/deep/sub")),
            "mcp__ccting__explore",
            json!({"query": "Leaf"}),
        )),
        json!({"query": "Leaf", "projectPath": root}),
    );
    expect_allow(
        decide_hook_output(&payload(
            at(&f.link.join("src/deep/sub")),
            "mcp__ccting__explore",
            json!({"query": "Leaf"}),
        )),
        json!({"query": "Leaf", "projectPath": root}),
    );
    expect_allow(
        decide_hook_output(&payload(
            at(&f.repo),
            "mcp__ccting__node",
            json!({"symbol": "leaf"}),
        )),
        json!({"symbol": "leaf", "projectPath": root}),
    );
}

#[test]
fn a_linked_worktree_resolves_to_its_own_root() {
    let f = fixture("hook-wt");
    expect_allow(
        decide_hook_output(&payload(
            at(&f.wt.join("src/deep/sub")),
            "mcp__ccting__explore",
            json!({"query": "Leaf"}),
        )),
        json!({"query": "Leaf", "projectPath": f.wt.to_str().unwrap()}),
    );
}

#[test]
fn anything_else_passes_through_with_no_answer() {
    let f = fixture("hook-pass");
    let explore = "mcp__ccting__explore";
    let q = json!({"query": "Foo bar"});
    assert_eq!(
        decide_hook_output(&payload(at(&f.plain), explore, q.clone())),
        None
    );
    assert_eq!(
        decide_hook_output(&payload(at(&f.repo), "Bash", json!({"command": "ls"}))),
        None
    );
    assert_eq!(
        decide_hook_output(&payload(
            at(&f.repo),
            "mcp__other__explore",
            q.clone()
        )),
        None
    );
    assert_eq!(decide_hook_output("not json"), None);
    assert_eq!(decide_hook_output(""), None);
    assert_eq!(decide_hook_output("[1,2]"), None);
    assert_eq!(
        decide_hook_output(&payload(
            at(&f.plain.join("no-such-dir")),
            explore,
            q.clone()
        )),
        None
    );
    assert_eq!(
        decide_hook_output(&payload(Value::Null, explore, q.clone())),
        None
    );
    assert_eq!(
        decide_hook_output(&payload(json!(42), explore, q.clone())),
        None
    );
    assert_eq!(
        decide_hook_output(&payload(at(&f.repo.join("README.md")), explore, q.clone())),
        None
    );
    for bad_input in [Value::Null, json!([1, 2]), json!("query")] {
        assert_eq!(
            decide_hook_output(&payload(at(&f.repo), explore, bad_input.clone())),
            None,
            "{bad_input}"
        );
    }
    let explicit_null =
        json!({"tool_name": explore, "tool_input": null, "cwd": f.repo.to_str().unwrap()})
            .to_string();
    assert_eq!(decide_hook_output(&explicit_null), None);
}
