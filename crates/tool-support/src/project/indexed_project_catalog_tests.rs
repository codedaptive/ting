// codechi:test rit
use super::test_project::{file_record, node, TestProject};
use ::shared::{Language, NodeKind};
use ::store::{Store, StoreBatch};
use std::sync::Arc;

#[test]
fn catalog_shares_one_revision_and_preserves_old_snapshots_after_a_write() {
    let fixture = TestProject::new("catalog", &[("a.rs", Language::Rust, 1)], false);
    let project = fixture.open();
    let first = project.catalog().unwrap();
    assert!(Arc::ptr_eq(&first, &project.catalog().unwrap()));

    let writer = Store::open_writer(project.db_path()).unwrap();
    let batch = StoreBatch {
        nodes: &[node("added", NodeKind::Function, "b.rs", Language::Rust)],
        edges: &[],
        references: &[],
        files: &[file_record("b.rs", Language::Rust, 1)],
    };
    writer.finish_index_job(&batch, &[], 2_000).unwrap();
    writer.close().unwrap();

    let current = project.graph.store().revision().unwrap();
    let next = project.catalog().unwrap();
    assert_ne!(first.loaded_revision(), Some(current));
    assert_eq!(next.loaded_revision(), Some(current));
    assert!(!Arc::ptr_eq(&first, &next));
    assert!(!first.has_lower_name("added"));
    assert!(next.has_lower_name("added"));
    assert!(Arc::ptr_eq(&next, &project.catalog().unwrap()));
}
