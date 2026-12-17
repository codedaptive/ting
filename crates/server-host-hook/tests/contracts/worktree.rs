use serde_json::{json, Value};
use server_host_hook::hook::run_worktree_hook;
use shared::{test_repo::{add_worktree, init_repo}, test_support::TempDir};
use std::io::Cursor;

#[test]
fn the_callers_checkout_overrides_the_supplied_path_and_keeps_other_arguments() {
    let dir = TempDir::new("hook-override");
    let repo = init_repo(&dir.join("main"));
    let linked = dir.join("linked");
    add_worktree(&repo, &linked);
    for root in [&repo, &linked] {
        std::fs::create_dir_all(root.join("src")).unwrap();
        let input = json!({"tool_name":"mcp__ccting__explore", "cwd":root.join("src"),
            "tool_input":{"query":"entry", "projectPath":"/wrong", "nested":[1,2]}});
        let mut out = Vec::new();
        assert_eq!(run_worktree_hook(&mut Cursor::new(input.to_string()), &mut out), 0);
        let reply: Value = serde_json::from_slice(&out).unwrap();
        let hook = &reply["hookSpecificOutput"];
        assert_eq!(hook["permissionDecision"], "allow");
        assert_eq!(hook["updatedInput"], json!({"query":"entry","projectPath":root,"nested":[1,2]}));
    }
}

#[test]
fn unrelated_calls_and_unusable_input_pass_silently() {
    let dir = TempDir::new("hook-pass");
    let repo = init_repo(&dir.join("main"));
    for input in [
        json!({"tool_name":"mcp__other__explore","cwd":repo,"tool_input":{}}).to_string(),
        json!({"tool_name":"mcp__ccting__explore","cwd":dir.path,"tool_input":{}}).to_string(),
        json!({"tool_name":"mcp__ccting__explore","cwd":repo,"tool_input":null}).to_string(),
        "{".to_string(),
    ] {
        let mut out = Vec::new();
        assert_eq!(run_worktree_hook(&mut Cursor::new(input), &mut out), 0);
        assert!(out.is_empty());
    }
}
