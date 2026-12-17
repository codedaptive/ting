// codechi:test zut
use super::worktree_hook_command;
use std::io::Cursor;

/// Set by the test below for the child it spawns: the command clears `GIT_*` variables from its own process,
/// so it runs only in a child, never in this process, whose environment every test shares.
const CHILD: &str = "CCTING_WORKTREE_HOOK_CHILD";

#[test]
fn child_clears_its_git_variables_and_prints_nothing_for_a_foreign_payload() {
    if std::env::var(CHILD).is_err() {
        return;
    }
    for payload in [
        "",
        "{oops",
        r#"{"tool_name":"Bash","tool_input":{},"cwd":"/"}"#,
    ] {
        let mut out = Vec::new();
        assert_eq!(
            worktree_hook_command(&mut Cursor::new(payload), &mut out),
            0
        );
        assert!(out.is_empty(), "{payload}");
    }
    assert!(std::env::var_os("GIT_DIR").is_none());
    assert!(std::env::var_os("git_ceiling_directories").is_none());
    assert_eq!(
        std::env::var("GIT_EXEC_PATH").as_deref(),
        Ok("/ccting/exec")
    );
}

#[test]
fn the_command_runs_in_a_child_process() {
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "worktree_hook_command_tests::child_clears_its_git_variables_and_prints_nothing_for_a_foreign_payload",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .env("GIT_DIR", "/nowhere/.git")
        .env("git_ceiling_directories", "/")
        .env("GIT_EXEC_PATH", "/ccting/exec")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("1 passed"), "{stdout}");
}
