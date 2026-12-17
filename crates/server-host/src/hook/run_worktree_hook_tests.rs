// codechi:test rit
use super::run_worktree_hook;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::io::{Cursor, Read};

/// A reader whose every read fails, standing for a closed or unreadable stdin.
struct Broken;

impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("closed"))
    }
}

#[test]
fn a_ccting_call_prints_one_json_line_and_exits_zero() {
    let tmp = TempDir::new("runhook-pin");
    let repo = init_repo(&tmp.join("repo"));
    let stdin = json!({"tool_name": "mcp__ccting__explore", "tool_input": {"query": "x"}, "cwd": repo.to_str().unwrap()});
    let mut out = Vec::new();
    assert_eq!(
        run_worktree_hook(&mut Cursor::new(stdin.to_string()), &mut out),
        0
    );
    let text = String::from_utf8(out).unwrap();
    assert!(
        text.ends_with('\n') && text.matches('\n').count() == 1,
        "{text:?}"
    );
    let v: serde_json::Value = serde_json::from_str(text.trim_end()).unwrap();
    assert_eq!(
        v["hookSpecificOutput"]["updatedInput"]["projectPath"],
        json!(repo.to_str().unwrap())
    );
}

#[test]
fn anything_else_prints_nothing_and_exits_zero() {
    let mut out = Vec::new();
    assert_eq!(run_worktree_hook(&mut Cursor::new("not json"), &mut out), 0);
    assert!(out.is_empty());
    assert_eq!(run_worktree_hook(&mut Cursor::new(""), &mut out), 0);
    assert!(out.is_empty());
    assert_eq!(run_worktree_hook(&mut Broken, &mut out), 0);
    assert!(out.is_empty());
}
