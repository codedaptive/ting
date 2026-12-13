//! Which calls reach the session's history: a failed call (missing or invalid query, a source that cannot be read) and
//! a call refused by index admission record nothing, while a completed answer counts even when it is empty.
use std::os::unix::fs::PermissionsExt;

use serde_json::json;
use ::shared::test_support::TempDir;
use ::search_text::js_length;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{ask, engine, explore, index_at, session, snapshot, ALPHA, BETA, BOTH};
use super::tool_explore_session_read::{call_count, project_of};

fn rejected_queries(label: &str, queries: &[Option<serde_json::Value>]) {
    let repo = IndexedRepo::new(label, &[("src/alpha.ts", ALPHA)]);
    let root = repo.root();
    let s = session(&engine(), root);
    for query in queries {
        let mut args = json!({"projectPath": root});
        if let Some(value) = query {
            args["query"] = value.clone();
        }
        let answer = ask(&s, "explore", args);
        assert!(answer.is_error, "{}", answer.text);
    }
    assert!(project_of(&snapshot(&s, root), root).is_none());
}

#[test]
fn rit_a_build_that_cannot_read_its_source_is_an_error_and_the_next_completed_call_is_the_first() {
    let repo = IndexedRepo::new("explore-session-unreadable", &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)]);
    let root = repo.root();
    let s = session(&engine(), root);
    std::fs::set_permissions(root.join("src/alpha.ts"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let failed = explore(&s, root, BOTH);
    std::fs::set_permissions(root.join("src/alpha.ts"), std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(failed.is_error, "{}", failed.text);
    assert!(project_of(&snapshot(&s, root), root).is_none());
    let next = explore(&s, root, BOTH);
    assert!(!next.is_error, "{}", next.text);
    let status = snapshot(&s, root);
    assert_eq!(call_count(&status, root), 1, "{status}");
    let first = project_of(&status, root).expect("the completed call is recorded");
    assert_eq!(first["calls"][0]["index"], 1);
}

fn rit_an_answer_refused_by_index_admission_records_nothing_and_leaves_the_slot_empty() {
    let base = TempDir::new("explore-session-admission");
    index_at(&base.path, &[("src/alpha.ts", ALPHA)]);
    let sub = base.path.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let s = session(&engine(), &sub);
    let refused = explore(&s, &sub, "alphaFlow");
    assert!(!refused.is_error, "{}", refused.text);
    assert!(
        refused.text.starts_with("This Ting session answers only for the repository"),
        "{}",
        refused.text
    );
    let status = snapshot(&s, &sub);
    assert_eq!(status["kind"], "empty", "{status}");
}

fn rit_a_completed_empty_answer_counts_as_a_call_with_no_files() {
    let repo = IndexedRepo::new("explore-session-empty", &[("src/alpha.ts", ALPHA)]);
    let root = repo.root();
    let s = session(&engine(), root);
    let empty = explore(&s, root, "ghostWidgetFactory");
    assert!(!empty.is_error, "{}", empty.text);
    assert!(empty.text.contains("No relevant code found"), "{}", empty.text);
    let status = snapshot(&s, root);
    let project = project_of(&status, root).expect("a completed call is recorded");
    assert_eq!(project["callCount"], 1);
    assert_eq!(project["calls"][0]["files"], json!([]));
    assert_eq!(project["calls"][0]["sourceBytes"], 0);
    assert_eq!(project["calls"][0]["responseBytes"], json!(js_length(&empty.text)));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, rejected_queries;
        rit_a_call_without_a_query_is_an_error_and_records_nothing: ("explore-session-no-query", &[None]),
        rit_an_empty_or_non_text_query_is_an_error_and_records_nothing: (
            "explore-session-bad-query", &[Some(json!("")), Some(json!(5))],
        ),
    );
    scenarios!(cases;
        rit_an_answer_refused_by_index_admission_records_nothing_and_leaves_the_slot_empty,
        rit_a_completed_empty_answer_counts_as_a_call_with_no_files,
    );
}
