use graph_data::{GraphError, StoreBatch};
use project_fake::record;
use project_fake::FakeProject;
use std::cell::Cell;


use repo_state_freshness::ChangesSinceIndexOptions;
use repo_state_freshness::PendingChangeCounts;
use ::tool_protocol::ProjectHandle;
use ::shared_model::Language;

use tool_status_facts::read_status_facts_with_measure;

fn measured(added: usize, modified: usize, removed: usize) -> Result<Option<PendingChangeCounts>, GraphError> {
    Ok(Some(PendingChangeCounts {
        added,
        modified,
        removed,
    }))
}

fn unreadable() -> GraphError {
    GraphError::Unreadable("failed measurement".into())
}

#[test]
fn rit_tools_status_facts_carry_the_measured_two_one_three_counts() {
    let project = FakeProject::with_rows("/project", &StoreBatch {
        files: &[record("src/a.rs", Language::Rust, "", 1)], ..Default::default()
    }).unwrap();
    let facts = read_status_facts_with_measure(&project, |_, _, _| measured(2, 1, 3)).unwrap();
    assert_eq!(facts.files, 1);
    assert_eq!(
        facts.changes,
        Some(PendingChangeCounts {
            added: 2,
            modified: 1,
            removed: 3
        })
    );
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_nothing_is_answered() {
    let project = FakeProject::with_rows("/project", &StoreBatch {
        files: &[record("src/a.rs", Language::Rust, "", 1)], ..Default::default()
    }).unwrap();
    let facts = read_status_facts_with_measure(&project, |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.changes), (1, None));
}

#[test]
fn rit_tools_status_facts_leave_the_count_unknown_when_the_measure_fails() {
    let project = FakeProject::with_rows("/project", &StoreBatch {
        files: &[record("src/a.rs", Language::Rust, "", 1)], ..Default::default()
    }).unwrap();
    let facts = read_status_facts_with_measure(&project, |_, _, _| Err(unreadable()))
        .expect("a failed measurement is not a failed status");
    assert_eq!((facts.files, facts.changes), (1, None));
}

#[test]
fn rit_tools_status_facts_hand_the_measure_the_trusted_root_reader_and_no_config_defaults_once() {
    let project = FakeProject::new("/project");
    let open = &project;
    let calls = Cell::new(0);
    let counted = &calls;
    // The seam takes an FnMut (a retried one-state read calls it again), and one read calls it once.
    let facts = read_status_facts_with_measure(open, move |root, store, options| {
        counted.set(counted.get() + 1);
        let defaults = ChangesSinceIndexOptions::default();
        assert_eq!(root, ProjectHandle::root(open));
        assert!(std::ptr::addr_eq(store, open.graph()));
        assert_eq!(store.layer_id(), open.graph().layer_id());
        assert_eq!(options.scan, defaults.scan);
        assert_eq!(options.timeout, defaults.timeout);
        Ok(Some(PendingChangeCounts::default()))
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(facts.changes, Some(PendingChangeCounts::default()));
}

#[test]
fn failed_latest_time_skips_measurement() {
    use graph_api::FileWrites;
    use graph_memory::MemoryGraph;
    use std::sync::Arc;

    let base = Arc::new(MemoryGraph::default());
    let project = FakeProject::new("/project").over_base(base.clone(), vec![]);
    base.write_batch(&StoreBatch {
        files: &[record("a.rs", Language::Rust, "", 0)], ..Default::default()
    }).unwrap();
    let graph = project.graph();
    assert!(graph.counts().is_ok());
    assert!(graph.node_kind_counts().is_ok());
    assert!(graph.file_language_counts().is_ok());
    let expected = graph.last_indexed_at().unwrap_err();
    assert!(matches!(expected, GraphError::StaleLayer { .. }));
    let error = read_status_facts_with_measure(&project, |_, _, _| {
        panic!("the timestamp failed before the measurement")
    }).unwrap_err();
    assert_eq!(error, expected.to_string());
}
