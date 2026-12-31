// codechi:test rit
use std::cell::Cell;
use std::path::PathBuf;

use rusqlite::Connection;

use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::database_path;
use ::store::StoreBatch;
use ::store::StoreError;
use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

use crate::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

use super::change_counts::ChangeCounts;
use super::read_status_facts_with_measure::read_status_facts_with_measure;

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

#[test]
fn rit_tools_status_facts_carry_the_measured_two_one_three_counts() {
    let project = TestProject::new(
        "status-facts-213",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts =
        read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| measured(2, 1, 3)).unwrap();
    assert_eq!(facts.files, 1);
    assert_eq!(
        facts.changes,
        Some(ChangeCounts {
            added: 2,
            modified: 1,
            removed: 3
        })
    );
}

#[test]
fn rit_tools_status_facts_carry_a_measured_zero_as_counts_not_unknown() {
    let project = TestProject::new(
        "status-facts-zero",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts =
        read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| measured(0, 0, 0)).unwrap();
    assert_eq!(facts.changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_nothing_is_answered() {
    let project = TestProject::new(
        "status-facts-none",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.changes), (1, None));
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_the_measure_fails() {
    let project = TestProject::new(
        "status-facts-err",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| Err(unreadable()))
        .expect("a failed measurement is not a failed status");
    assert_eq!((facts.files, facts.changes), (1, None));
}

#[test]
fn rit_tools_status_facts_hand_the_measure_the_trusted_root_reader_and_no_config_defaults_once() {
    let project = TestProject::new("status-facts-seam-inputs", &[], false);
    let opened = project.open();
    let open = &opened;
    let calls = Cell::new(0);
    let counted = &calls;
    let facts = read_status_facts_with_measure(open, &StatusLineage::NotRead, move |root, store, options| {
        counted.set(counted.get() + 1);
        let defaults = ChangesSinceIndexOptions::default();
        assert_eq!(root, ProjectHandle::root(open));
        assert_eq!(store.path(), open.graph().store().path());
        assert_eq!(store.path(), database_path(root).as_path());
        let batch = StoreBatch {
            nodes: &[],
            edges: &[],
            references: &[],
            files: &[],
        };
        assert!(
            matches!(store.write_batch(&batch), Err(StoreError::ReadOnly)),
            "the measurement's store must be a reader"
        );
        assert_eq!(options.scan, defaults.scan);
        assert_eq!(options.timeout, defaults.timeout);
        Ok(Some(PendingChangeCounts::default()))
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(facts.changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_facts_report_the_sidecar_without_loading_it() {
    for (label, present) in [("status-sidecar-on", true), ("status-sidecar-off", false)] {
        let project = TestProject::new(label, &[("src/a.rs", Language::Rust, 1)], present);
        let opened = project.open();
        let facts = read_status_facts_with_measure(&opened, &StatusLineage::NotRead, |_, _, _| Ok(None)).unwrap();
        assert_eq!(facts.search_sidecar, present, "{label}");
        assert_eq!(opened.pooled_search_readers(), 0, "{label}");
    }
}

#[test]
fn rit_tools_status_facts_skip_the_measure_when_the_latest_time_read_fails() {
    let record = FileRecord {
        indexed_at: 9_000,
        ..file_record("src/a.rs", Language::Rust, 1)
    };
    let project = TestProject::with_rows("status-facts-short-circuit", &[], &[], &[record], false);
    let conn = Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE files SET indexed_at = 'later' WHERE path = 'src/a.rs'",
        [],
    )
    .unwrap();
    let calls = Cell::new(0);
    let err = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| {
        calls.set(calls.get() + 1);
        Ok(None)
    })
    .unwrap_err();
    assert!(
        err.starts_with("index row: column indexed_at holds "),
        "{err}"
    );
    assert_eq!(
        calls.get(),
        0,
        "the store's failure must stop the status before the measurement"
    );
}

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

#[test]
fn rit_reads_the_counts_by_name_the_size_and_the_latest_indexing() {
    let files = [
        ("src/a.rs", Language::Rust, 3),
        ("src/b.rs", Language::Rust, 2),
        ("tool.py", Language::Python, 1),
    ];
    let project = TestProject::new("status-facts", &files, true);
    let facts =
        read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| measured(0, 0, 3)).unwrap();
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
    let facts = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.last_indexed_ms), (0, None));
    assert!(!facts.search_sidecar);
    assert!(facts.nodes_by_kind.is_empty() && facts.files_by_language.is_empty());
}

#[test]
fn rit_tools_index_status_latest_time_is_the_largest_indexed_at_in_any_order() {
    let records = three_files_indexed_at_different_times();
    let project = TestProject::with_rows("status-latest-max", &[], &[], &records, false);
    let facts = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| Ok(None)).unwrap();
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
    let facts = read_status_facts_with_measure(&opened, &StatusLineage::NotRead, |_, _, _| Ok(None))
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
    let err = read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| Ok(None)).unwrap_err();
    assert!(
        err.starts_with("index row: column indexed_at holds "),
        "{err}"
    );
    assert!(err.ends_with(", expected integer"), "{err}");
}

#[test]
fn rit_tools_status_changes_an_empty_index_keeps_an_injected_zero_measurement_in_the_facts() {
    let project = TestProject::new("status-changes-empty", &[], false);
    let facts =
        read_status_facts_with_measure(&project.open(), &StatusLineage::NotRead, |_, _, _| measured(0, 0, 0)).unwrap();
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
        read_status_facts_with_measure(&opened, &StatusLineage::NotRead, |_, store, _| store.file_hashes().map(|_| None))
            .expect("a failed measurement is not a failed status");
    assert_eq!(
        (facts.files, facts.last_indexed_ms, facts.changes),
        (3, Some(9_000), None)
    );
}

const G41: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const G42: &str = "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae";
const G43: &str = "fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9";

#[test]
fn rit_tools_status_facts_preserve_the_lineage_given() {
    let project = TestProject::new("status-facts-lineage", &[], false);
    let cases = [
        ("not read", StatusLineage::NotRead),
        ("read", StatusLineage::Read(vec![StatusLineageStep {
            branch: "feature".into(),
            parent: Some("main".into()),
            scope_digest: "scope-digest".into(),
            newest: Some(StatusLineageGraph {
                id: G42.into(),
                commit: "a1b2c3d4".into(),
                state: "published".into(),
            }),
            in_progress: Some(StatusLineageGraph {
                id: G43.into(),
                commit: "c1d2e3f4".into(),
                state: "preparing".into(),
            }),
            pinned: Some(StatusLineageGraph {
                id: G41.into(),
                commit: "b1c2d3e4".into(),
                state: "retiring".into(),
            }),
        }])),
    ];
    for (name, lineage) in cases {
        let facts = read_status_facts_with_measure(&project.open(), &lineage, |_, _, _| Ok(None)).unwrap();
        assert_eq!(facts.lineage, lineage, "{name}");
    }
}
