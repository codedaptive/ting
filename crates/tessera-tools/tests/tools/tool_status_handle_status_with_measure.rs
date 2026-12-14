use std::cell::Cell;
use std::path::PathBuf;

use serde_json::{json, Map};

use ::tool_protocol::ToolResult;
use ::shared::Language;
use ::store::StoreError;
use repo_state_freshness::PendingChangeCounts;
use ::repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_support::project::test_project::TestProject;

use ::tool_status::handlers::status::handle_status_with_measure::handle_status_with_measure;

const UNKNOWN_LINE: &str = "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is current)";

fn measured(
    added: usize,
    modified: usize,
    removed: usize,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    Ok(Some(PendingChangeCounts {
        added,
        modified,
        removed,
    }))
}

fn unreadable() -> StoreError {
    StoreError::Unreadable {
        path: PathBuf::from("index.db"),
        reason: "the test's failed measurement".into(),
    }
}

fn text(result: &ToolResult) -> &str {
    &result.content[0].text
}

fn rit_tools_status_handler_renders_the_injected_counts_line_once() {
    let project = TestProject::new(
        "status-handler-counts",
        &[("a.rs", Language::Rust, 1)],
        false,
    );
    let calls = Cell::new(0);
    let result = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| {
        calls.set(calls.get() + 1);
        measured(2, 1, 3).map_err(Into::into)
    });
    assert!(!result.is_error, "{}", text(&result));
    assert!(
        text(&result).contains("\n**Changes since index:** 2 added, 1 modified, 3 removed\n"),
        "{}",
        text(&result)
    );
    assert_eq!(calls.get(), 1);
}

fn rit_tools_status_handler_renders_the_unknown_line_for_no_answer_and_for_a_failed_measure() {
    let project = TestProject::new(
        "status-handler-unknown",
        &[("a.rs", Language::Rust, 1)],
        false,
    );
    let none = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| Ok(None));
    let failed = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| {
        Err(unreadable().into())
    });
    for result in [&none, &failed] {
        assert!(!result.is_error, "{}", text(result));
        assert!(
            text(result).contains(&format!("\n{UNKNOWN_LINE}\n")),
            "{}",
            text(result)
        );
    }
}

fn rit_tools_status_handler_names_a_borrowed_index_through_the_mismatch() {
    let project = TestProject::new(
        "status-handler-mismatch",
        &[("a.rs", Language::Rust, 1)],
        false,
    );
    let mismatch = WorktreeIndexMismatch {
        worktree_root: PathBuf::from("/repo/wt"),
        index_root: PathBuf::from("/repo/main"),
    };
    let result =
        handle_status_with_measure(&project.open(), &Map::new(), Some(&mismatch), |_, _, _| {
            Ok(None)
        });
    assert!(!result.is_error, "{}", text(&result));
    assert!(
        text(&result).starts_with(
            "**Ting Status**\n\n> ⚠ This Ting index belongs to a different git working tree.\n>   Running in: /repo/wt\n>   Index from: /repo/main\n"
        ),
        "{}",
        text(&result)
    );
}

fn rit_tools_status_handler_ignores_the_call_arguments() {
    let project = TestProject::new("status-handler-args", &[("a.rs", Language::Rust, 1)], false);
    let mut args = Map::new();
    args.insert("projectPath".into(), json!("/elsewhere"));
    args.insert("path".into(), json!(5));
    args.insert("pattern".into(), json!([]));
    let with_args = handle_status_with_measure(&project.open(), &args, None, |_, _, _| Ok(None));
    let bare = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| Ok(None));
    assert_eq!(with_args, bare);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_tools_status_handler_renders_the_injected_counts_line_once,
        rit_tools_status_handler_renders_the_unknown_line_for_no_answer_and_for_a_failed_measure,
        rit_tools_status_handler_names_a_borrowed_index_through_the_mismatch,
        rit_tools_status_handler_ignores_the_call_arguments,
    );
}
