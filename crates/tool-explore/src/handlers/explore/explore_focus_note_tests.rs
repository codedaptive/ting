// codechi:test zut
use super::explore_focus_note::explore_focus_note;
use ::tool_support::handlers::focus::SESSION_FOCUS_ARG;
use serde_json::{json, Map};

#[test]
fn no_note_without_known_prefixes_or_without_dropped_results() {
    let args = Map::new();
    let src = vec!["src".to_string()];
    assert_eq!(explore_focus_note(&args, None, true), "");
    assert_eq!(explore_focus_note(&args, Some(src.as_slice()), false), "");
}

#[test]
fn a_dropped_result_names_the_index_prefixes_it_was_focused_to() {
    let prefixes = vec!["src/other".to_string()];
    assert_eq!(
        explore_focus_note(&Map::new(), Some(prefixes.as_slice()), true),
        " Results outside this session's focus (src/other) are left out; pass scope: \"repo\" to include them."
    );
}

#[test]
fn without_index_prefixes_the_session_focus_entries_are_named() {
    let mut args = Map::new();
    args.insert(SESSION_FOCUS_ARG.into(), json!(["src/a", "lib"]));
    let empty: Vec<String> = Vec::new();
    assert_eq!(
        explore_focus_note(&args, Some(empty.as_slice()), true),
        " Results outside this session's focus (src/a, lib) are left out; pass scope: \"repo\" to include them."
    );
}
