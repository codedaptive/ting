// codechi:test rit
use std::path::PathBuf;

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::tool_failure::tool_failure;
use ::tool_support::handlers::OneStateAnswer;

use super::change_counts::ChangeCounts;
use super::handle_status_result::handle_status_result;
use super::render_status::render_status;
use super::status_facts::StatusFacts;

fn mismatch() -> WorktreeIndexMismatch {
    WorktreeIndexMismatch {
        worktree_root: PathBuf::from("/repo/wt"),
        index_root: PathBuf::from("/repo/main"),
    }
}

fn status_body(answer: OneStateAnswer) -> String {
    match answer {
        OneStateAnswer::Answer { body, tail, completeness, used } => {
            assert_eq!((tail.as_str(), completeness, used.len()), ("", None, 0));
            body
        }
        OneStateAnswer::Failed(result) => panic!("expected an answer, got {result:?}"),
        OneStateAnswer::StaleLayerGuidance { tail, .. } => panic!("expected an answer, got guidance {tail}"),
    }
}

#[test]
fn successful_facts_are_the_status_renderer_text_alone() {
    let counted = StatusFacts {
        files: 4,
        nodes: 7,
        last_indexed_ms: Some(9_000),
        changes: Some(ChangeCounts {
            added: 2,
            modified: 1,
            removed: 3,
        }),
        ..StatusFacts::default()
    };
    let mismatch = mismatch();
    for (facts, mismatch) in [(counted, None), (StatusFacts::default(), Some(&mismatch))] {
        let expected = render_status(&facts, mismatch);
        assert_eq!(status_body(handle_status_result(Ok(facts), mismatch)), expected);
    }
}

#[test]
fn failed_facts_use_the_store_error_as_the_tool_failure() {
    let error = "index row: column indexed_at holds text, expected integer";
    let failed: Option<ToolResult> = match handle_status_result(Err(error.into()), Some(&mismatch())) {
        OneStateAnswer::Failed(result) => Some(result),
        OneStateAnswer::Answer { .. } | OneStateAnswer::StaleLayerGuidance { .. } => None,
    };
    assert_eq!(failed, Some(tool_failure(error)));
}
