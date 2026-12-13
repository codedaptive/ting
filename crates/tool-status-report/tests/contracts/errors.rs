use shared::Language;
use store::location::database_path;
use tool_status_report::handle_status;
use tool_support::project::test_project::TestProject;

#[test]
fn a_store_error_is_a_tool_failure_without_an_index_footer() {
    let repo = TestProject::new("status-error", &[("a.rs", Language::Rust, 1)], false);
    rusqlite::Connection::open(database_path(repo.root()))
        .unwrap()
        .execute("UPDATE files SET indexed_at = 'later'", [])
        .unwrap();
    let result = handle_status(&repo.open(), &Default::default(), None);
    let text = &result.content[0].text;
    assert!(result.is_error && text.contains("column indexed_at"), "{text}");
    assert!(!text.contains("Index:"));
}

#[test]
fn successful_status_ends_with_the_read_index_state() {
    let repo = TestProject::new("status-ok", &[("a.rs", Language::Rust, 1)], false);
    let result = handle_status(&repo.open(), &Default::default(), None);
    let text = &result.content[0].text;
    assert!(!result.is_error && text.contains("**Files indexed:** 1"), "{text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
    assert!(!text.contains("Stale:"));
}
