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
        read_status_facts_with_measure(&project.open(), |_, _, _| measured(2, 1, 3)).unwrap();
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
        read_status_facts_with_measure(&project.open(), |_, _, _| measured(0, 0, 0)).unwrap();
    assert_eq!(facts.changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_nothing_is_answered() {
    let project = TestProject::new(
        "status-facts-none",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts = read_status_facts_with_measure(&project.open(), |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.changes), (1, None));
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_the_measure_fails() {
    let project = TestProject::new(
        "status-facts-err",
        &[("src/a.rs", Language::Rust, 1)],
        false,
    );
    let facts = read_status_facts_with_measure(&project.open(), |_, _, _| Err(unreadable()))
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
    // The seam takes an FnMut (a retried one-state read calls it again), and one read calls it once.
    let facts = read_status_facts_with_measure(open, move |root, store, options| {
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
        let facts = read_status_facts_with_measure(&opened, |_, _, _| Ok(None)).unwrap();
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
    let err = read_status_facts_with_measure(&project.open(), |_, _, _| {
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
