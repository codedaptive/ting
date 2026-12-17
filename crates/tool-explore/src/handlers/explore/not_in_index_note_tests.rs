// codechi:test rit
use super::not_in_index_note::not_in_index_note;
use shared::PROGRAM_NAME;
#[test]
fn zut_a_missing_name_note_distinguishes_the_queries_other_matches() {
    let note = not_in_index_note(&["ghostWidgetFactory".into()], true);
    assert!(note.starts_with("> **Not in the index:** `ghostWidgetFactory`."));
    assert!(note.contains("matches the query's other words, not it."));
    assert!(note.contains(&format!("`{PROGRAM_NAME} status` shows what is")));
    assert!(note.contains("the user can include that folder"));
    assert!(!not_in_index_note(&["a".into(), "b".into()], false).contains("other words"));
}
