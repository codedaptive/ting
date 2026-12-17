// codechi:test zut
use super::nothing_in_focus_text;
use serde_json::json;

#[test]
fn names_index_prefixes_or_the_session_entries_for_a_disjoint_index() {
    let args = json!({"__cgSessionFocus":["sub/src", "lib"]});
    let args = args.as_object().unwrap();
    assert_eq!(nothing_in_focus_text(args, &["src".into()]), "No results inside this session's focus (src). Pass scope: \"repo\" to search the whole repository.");
    assert_eq!(nothing_in_focus_text(args, &[]), "No results inside this session's focus (sub/src, lib). Pass scope: \"repo\" to search the whole repository.");
}
