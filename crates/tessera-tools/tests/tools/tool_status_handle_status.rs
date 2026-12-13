use std::cell::Cell;

use rusqlite::Connection;
use serde_json::Map;

use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::database_path;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

use ::tool_status::handlers::status::handle_status_with_measure::handle_status_with_measure;

fn zit_status_index_state_after_languages() {
    let project = TestProject::new("status-index-state", &[("a.rs", Language::Rust, 2)], false);
    let result = ::tool_status::handlers::status::handle_status::handle_status(&project.open(), &Map::new(), None);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(text.ends_with("**Languages:**\n- rust: 1\n\nIndex: no revision write 1"), "{text}");
}

fn rit_answers_the_status_text_of_the_project() {
    let project = TestProject::new("status", &[("a.rs", Language::Rust, 2)], false);
    let result = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| Ok(None));
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(text.starts_with("**Ting Status**\n\n**Files indexed:** 1\n**Total nodes:** 2\n"));
    assert!(text.ends_with("**Languages:**\n- rust: 1\n\nIndex: no revision write 1"), "{text}");
}

fn rit_tools_index_status_line_names_the_latest_indexing_when_file_records_do_not_decode() {
    let record = FileRecord {
        indexed_at: 9_000,
        ..file_record("src/a.rs", Language::Rust, 1)
    };
    let project = TestProject::with_rows("status-line-undecodable", &[], &[], &[record], false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute("UPDATE files SET content_hash = X'00'", [])
        .unwrap();
    let result = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| Ok(None));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Files indexed:** 1\n"), "{text}");
    assert!(
        text.contains("\n**Latest file indexed:** 1970-01-01T00:00:09.000Z\n"),
        "{text}"
    );
}

fn rit_tools_index_status_an_empty_index_renders_the_latest_line_as_never() {
    let project = TestProject::new("status-line-empty", &[], false);
    let result = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| Ok(None));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(
        text.contains("\n**Latest file indexed:** never\n"),
        "{text}"
    );
}

#[test]
fn rit_tools_index_status_a_store_read_failure_answers_the_tool_failure_with_the_store_text() {
    let record = FileRecord {
        indexed_at: 9_000,
        ..file_record("src/a.rs", Language::Rust, 1)
    };
    let project = TestProject::with_rows("status-line-text", &[], &[], &[record], false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute("UPDATE files SET indexed_at = 'later'", [])
        .unwrap();
    let calls = Cell::new(0);
    let result = handle_status_with_measure(&project.open(), &Map::new(), None, |_, _, _| {
        calls.set(calls.get() + 1);
        Ok(None)
    });
    let text = &result.content[0].text;
    assert!(result.is_error, "{text}");
    assert!(
        text.contains("Tool execution failed: index row: column indexed_at holds "),
        "{text}"
    );
    assert!(
        text.contains(", expected integer. This is an internal Ting error"),
        "{text}"
    );
    assert_eq!(
        calls.get(),
        0,
        "a failed store read stops the status before the measurement"
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_status_index_state_after_languages,
        rit_answers_the_status_text_of_the_project,
        rit_tools_index_status_line_names_the_latest_indexing_when_file_records_do_not_decode,
        rit_tools_index_status_an_empty_index_renders_the_latest_line_as_never,
    );
}
