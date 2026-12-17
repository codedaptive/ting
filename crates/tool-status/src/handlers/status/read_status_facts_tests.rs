// codechi:test rit
use rusqlite::Connection;

use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::database_path;
use ::store::StoreError;
use ::repo_state::PendingChangeCounts;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

use super::change_counts::ChangeCounts;
use super::read_status_facts_with_measure::read_status_facts_with_measure;

/// Three files indexed at 4,000, 9,000 and 2,000: the latest is neither the first nor the last recorded.
fn three_files_indexed_at_different_times() -> [FileRecord; 3] {
    [
        FileRecord {
            indexed_at: 4_000,
            ..file_record("src/a.rs", Language::Rust, 1)
        },
        FileRecord {
            indexed_at: 9_000,
            ..file_record("src/b.rs", Language::Rust, 1)
        },
        FileRecord {
            indexed_at: 2_000,
            ..file_record("src/c.rs", Language::Rust, 1)
        },
    ]
}

/// The measurement the owner gives for these counts, handed over without a worker.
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

#[test]
fn rit_reads_the_counts_by_name_the_size_and_the_latest_indexing() {
    let files = [
        ("src/a.rs", Language::Rust, 3),
        ("src/b.rs", Language::Rust, 2),
        ("tool.py", Language::Python, 1),
    ];
    let project = TestProject::new("status-facts", &files, true);
    let facts =
        read_status_facts_with_measure(&project.open(), |_, _, _| measured(0, 0, 3)).unwrap();
    assert_eq!((facts.files, facts.nodes, facts.edges), (3, 6, 0));
    assert!(facts.db_bytes > 0);
    assert_eq!(facts.last_indexed_ms, Some(1_000));
    assert_eq!(
        facts.changes,
        Some(ChangeCounts {
            added: 0,
            modified: 0,
            removed: 3
        })
    );
    assert!(facts.search_sidecar);
    assert_eq!(facts.pending_references, 0);
    assert_eq!(
        facts.nodes_by_kind,
        [("file".to_string(), 3), ("function".to_string(), 3)]
    );
    assert_eq!(
        facts.files_by_language,
        [("python".to_string(), 1), ("rust".to_string(), 2)]
    );
}

#[test]
fn rit_an_empty_index_has_no_latest_time_and_no_sidecar_says_so() {
    let project = TestProject::new("status-facts-empty", &[], false);
    let facts = read_status_facts_with_measure(&project.open(), |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.last_indexed_ms), (0, None));
    assert!(!facts.search_sidecar);
    assert!(facts.nodes_by_kind.is_empty() && facts.files_by_language.is_empty());
}

#[test]
fn rit_tools_index_status_latest_time_is_the_largest_indexed_at_in_any_order() {
    let records = three_files_indexed_at_different_times();
    let project = TestProject::with_rows("status-latest-max", &[], &[], &records, false);
    let facts = read_status_facts_with_measure(&project.open(), |_, _, _| Ok(None)).unwrap();
    assert_eq!(facts.last_indexed_ms, Some(9_000));
}

#[test]
fn rit_tools_index_status_latest_time_is_read_when_file_records_do_not_decode() {
    let records = three_files_indexed_at_different_times();
    let project = TestProject::with_rows("status-latest-undecodable", &[], &[], &records, false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE files SET content_hash = X'00' WHERE path = 'src/a.rs'",
        [],
    )
    .unwrap();
    let opened = project.open();
    let store = opened.graph().store();
    assert!(
        store.all_files().is_err(),
        "the fixture must break a whole-record read"
    );
    assert_eq!(store.last_indexed_at().unwrap(), Some(9_000));
    let facts = read_status_facts_with_measure(&opened, |_, _, _| Ok(None))
        .expect("the latest time comes from the store's aggregate, not the file records");
    assert_eq!((facts.files, facts.last_indexed_ms), (3, Some(9_000)));
}

#[test]
fn rit_tools_index_status_a_store_read_failure_is_the_store_error_text() {
    let record = FileRecord {
        indexed_at: 9_000,
        ..file_record("src/a.rs", Language::Rust, 1)
    };
    let project = TestProject::with_rows("status-latest-text", &[], &[], &[record], false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE files SET indexed_at = 'later' WHERE path = 'src/a.rs'",
        [],
    )
    .unwrap();
    let err = read_status_facts_with_measure(&project.open(), |_, _, _| Ok(None)).unwrap_err();
    assert!(
        err.starts_with("index row: column indexed_at holds "),
        "{err}"
    );
    assert!(err.ends_with(", expected integer"), "{err}");
}

/// On an empty index, injected `measured(0, 0, 0)` reaches `StatusFacts::changes` as counts, not unknown.
/// The owner-backed empty-index test is in `crates/tessera/tests/tools/tool_status_changes.rs`.
#[test]
fn rit_tools_status_changes_an_empty_index_keeps_an_injected_zero_measurement_in_the_facts() {
    let project = TestProject::new("status-changes-empty", &[], false);
    let facts =
        read_status_facts_with_measure(&project.open(), |_, _, _| measured(0, 0, 0)).unwrap();
    assert_eq!(facts.changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_changes_an_undecodable_file_hash_leaves_the_count_unknown_and_keeps_the_latest_time(
) {
    let records = three_files_indexed_at_different_times();
    let project =
        TestProject::with_rows("status-changes-hash-undecodable", &[], &[], &records, false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE files SET content_hash = X'00' WHERE path = 'src/a.rs'",
        [],
    )
    .unwrap();
    let opened = project.open();
    assert!(
        opened.graph().store().file_hashes().is_err(),
        "the fixture must break the owner's hash read"
    );
    let facts =
        read_status_facts_with_measure(&opened, |_, store, _| store.file_hashes().map(|_| None))
            .expect("a failed measurement is not a failed status");
    assert_eq!(
        (facts.files, facts.last_indexed_ms, facts.changes),
        (3, Some(9_000), None)
    );
}
