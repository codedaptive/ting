//! The `checkpoint` footer of `ProjectTool::call_with_answer` over a real index: `IndexedRepo` indexes a temp folder
//! outside any git work tree, so the revision and dirty-path reads fail (`head=none dirty=none`), and the pending
//! count is the real inline measurement on disk (no deadline, so load cannot make it unknown). The footer's count takes
//! no measurement timeout, so these tests share no lock with the status tests, and a default timeout of 0 still gives
//! a count.

use serde_json::{json, Map, Value};
use ::repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use ::tool_support::registry::project_tool::ProjectTool;
use ::cli_registry::tool_registry;

use crate::indexed_repo::IndexedRepo;
use crate::tool_status_changes::status_calls::status_calls;

fn definition() -> Value {
    json!({})
}

fn unused_answer(_: &IndexedProject, _: &Map<String, Value>, _: Option<&WorktreeIndexMismatch>) -> ToolResult {
    ToolResult::text("the handler is replaced by the call's answer")
}

/// One indexed file, `src/a.rs`, written on disk.
fn one_file_repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/a.rs", "pub fn a() {}\n")])
}

fn tool_call(repo: &IndexedRepo, args: Value) -> ToolCall {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    }
}

/// The text of `answer` as `call_with_answer` returns it for a call with `args` on `repo`.
fn answered_text(repo: &IndexedRepo, args: Value, answer: ToolResult) -> String {
    let tool = ProjectTool { name: "files", definition, answer: unused_answer, worktree_notice: true };
    let result = tool.call_with_answer(&tool_call(repo, args), false, |_, _, _| answer).unwrap();
    result.content[0].text.clone()
}

fn rit_tools_checkpoint_an_unchanged_repo_ends_the_answer_with_a_fresh_checkpoint() {
    let repo = one_file_repo("checkpoint-unchanged");
    let text = answered_text(&repo, json!({"checkpoint": true}), ToolResult::text("old"));
    assert_eq!(text, "old\n\nCheckpoint: head=none dirty=none pending=0 fresh=yes");
}

fn rit_tools_checkpoint_a_deleted_indexed_file_is_one_pending_and_not_fresh() {
    let repo = one_file_repo("checkpoint-deleted");
    std::fs::remove_file(repo.root().join("src/a.rs")).unwrap();
    let text = answered_text(&repo, json!({"checkpoint": true}), ToolResult::text("old"));
    assert_eq!(text, "old\n\nCheckpoint: head=none dirty=none pending=1 fresh=no");
}

fn rit_tools_checkpoint_without_checkpoint_the_answer_is_unchanged() {
    let repo = one_file_repo("checkpoint-absent");
    let text = answered_text(&repo, json!({}), ToolResult::text("old"));
    assert_eq!(text, "old");
}

fn rit_tools_checkpoint_an_error_answer_gets_no_checkpoint_line() {
    let repo = one_file_repo("checkpoint-error");
    let text = answered_text(&repo, json!({"checkpoint": true}), ToolResult { is_error: true, ..ToolResult::text("bad") });
    assert_eq!(text, "bad");
}

fn rit_tools_checkpoint_the_served_files_tool_ends_with_the_measured_checkpoint() {
    // A deletion makes the expected count 1, which neither an unmeasured (unknown) nor a constant fresh footer gives.
    let repo = one_file_repo("checkpoint-served");
    std::fs::remove_file(repo.root().join("src/a.rs")).unwrap();
    let call = tool_call(&repo, json!({"checkpoint": true}));
    let result = tool_registry().get("files").unwrap().call(&call).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.ends_with("\n\nCheckpoint: head=none dirty=none pending=1 fresh=no"), "{text}");
}

fn rit_tools_checkpoint_a_zero_measurement_timeout_still_counts_the_pending_file() {
    // The footer counts inline with no deadline. The status tests' lock is held while the process-wide default
    // measurement timeout is 0 (each status test sets its own bound when it takes the lock).
    let repo = one_file_repo("checkpoint-zero-timeout");
    std::fs::remove_file(repo.root().join("src/a.rs")).unwrap();
    let _status = status_calls();
    ::repo_state_freshness::set_default_measurement_timeout(std::time::Duration::ZERO);
    let text = answered_text(&repo, json!({"checkpoint": true}), ToolResult::text("old"));
    assert_eq!(text, "old\n\nCheckpoint: head=none dirty=none pending=1 fresh=no");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_tools_checkpoint_an_unchanged_repo_ends_the_answer_with_a_fresh_checkpoint,
        rit_tools_checkpoint_a_deleted_indexed_file_is_one_pending_and_not_fresh,
        rit_tools_checkpoint_without_checkpoint_the_answer_is_unchanged,
        rit_tools_checkpoint_an_error_answer_gets_no_checkpoint_line,
        rit_tools_checkpoint_the_served_files_tool_ends_with_the_measured_checkpoint,
        rit_tools_checkpoint_a_zero_measurement_timeout_still_counts_the_pending_file,
    );
}
