//! A poisoned lock or unknown slot type makes explore answer untracked without adding a slot error. The unknown value
//! is preserved and poison is not cleared; ordinary validation or build failures can still fail the answer.
//! A bare `Tool::call` never reaches the slot, and the wire carries only answer text, not internal history.
//! The drop-count probe checks that explore does not destroy another tool's stored value.
use std::ffi::OsStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::json;
use ::tool_explore::explore::dedup::with_explore_dedup;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{engine, engine_with_drops, explore, probe, session, snapshot, ALPHA, BETA, BOTH};
use super::tool_explore_session_read::{call_count, pointed_at};

fn two_files(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)])
}

#[test]
fn rit_a_poisoned_slot_leaves_explore_answering_untracked_and_stays_poisoned() {
    let repo = two_files("explore-session-poison");
    let root = repo.root();
    let s = session(&engine(), root);
    probe(&s, root, json!({"op": "poison"}));
    let first = explore(&s, root, BOTH);
    assert!(!first.is_error, "{}", first.text);
    assert!(first.text.contains("alpha-body") && first.text.contains("beta-body"), "{}", first.text);
    let second = explore(&s, root, BOTH);
    assert_eq!(second.text, first.text);
    assert!(pointed_at(&second.text).is_empty(), "{}", second.text);
    let status = probe(&s, root, json!({"op": "snapshot"}));
    assert_eq!(status["kind"], "poisoned", "{status}");
    assert_eq!(status["poisoned"], true, "{status}");
}

fn rit_an_unknown_value_in_the_slot_is_kept_and_explore_answers_untracked() {
    let repo = two_files("explore-session-unknown");
    let root = repo.root();
    let s = session(&engine(), root);
    let stored = probe(&s, root, json!({"op": "store_unknown"}));
    assert_eq!(stored["kind"], "unknown", "{stored}");
    let first = explore(&s, root, BOTH);
    let second = explore(&s, root, BOTH);
    assert!(!first.is_error, "{}", first.text);
    assert_eq!(second.text, first.text);
    assert!(pointed_at(&second.text).is_empty(), "{}", second.text);
    let status = probe(&s, root, json!({"op": "snapshot"}));
    assert_eq!(status["kind"], "unknown", "{status}");
    assert_eq!(status["value"], 7, "{status}");
}

fn rit_an_unknown_value_is_never_dropped_by_explore() {
    let repo = two_files("explore-session-drop");
    let root = repo.root();
    let drops = Arc::new(AtomicUsize::new(0));
    let s = session(&engine_with_drops(drops.clone()), root);
    let stored = probe(&s, root, json!({"op": "store_drop_watch"}));
    assert_eq!(stored["kind"], "unknown", "{stored}");
    explore(&s, root, BOTH);
    explore(&s, root, BOTH);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert_eq!(probe(&s, root, json!({"op": "snapshot"}))["kind"], "unknown");
}

fn rit_a_bare_call_stays_untracked_beside_a_session_with_history() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let repo = two_files("explore-session-bare");
        let root = repo.root();
        let s = session(&engine(), root);
        explore(&s, root, BOTH);
        assert_eq!(pointed_at(&explore(&s, root, BOTH).text).len(), 1);
        let bare = repo.text("explore", json!({"query": BOTH}));
        assert!(bare.contains("alpha-body") && bare.contains("beta-body"), "{bare}");
        assert!(pointed_at(&bare).is_empty(), "{bare}");
        assert_eq!(call_count(&snapshot(&s, root), root), 2);
    });
}

fn rit_explore_writes_nothing_to_the_wire_but_its_text() {
    let repo = two_files("explore-session-wire");
    let root = repo.root();
    let s = session(&engine(), root);
    explore(&s, root, BOTH);
    let answer = explore(&s, root, BOTH);
    let keys: Vec<&str> = answer.result.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["content"], "{}", answer.result);
    for banned in ["_cgExploreEmission", "_cgExploreSession", "callCount", "projectRoot"] {
        assert!(!answer.text.contains(banned), "{banned} leaked: {}", answer.text);
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_an_unknown_value_in_the_slot_is_kept_and_explore_answers_untracked,
        rit_an_unknown_value_is_never_dropped_by_explore,
        rit_a_bare_call_stays_untracked_beside_a_session_with_history,
        rit_explore_writes_nothing_to_the_wire_but_its_text,
    );
}
