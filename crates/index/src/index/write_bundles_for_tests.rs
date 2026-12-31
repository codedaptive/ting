// codechi:test zut
use std::cell::RefCell;

use super::bundle_writes::BundleWrites;
use super::write_bundles_for::write_bundles_for;
use super::{FileBundle, FileOutcome};
use ::shared::{Language, Node, NodeKind};
use ::store::{BatchReport, StoreBatch, StoreError};

#[derive(Default)]
struct StandIn {
    calls: RefCell<Vec<(&'static str, Vec<String>)>>,
}

impl StandIn {
    fn record(&self, call: &'static str, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.calls.borrow_mut().push((call, batch.nodes.iter().map(|n| n.id.clone()).collect()));
        Ok(BatchReport::default())
    }
}

impl BundleWrites for StandIn {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.record("write_batch", batch)
    }

    fn write_cold_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.record("write_cold_batch", batch)
    }
}

fn bundle(path: &str, ids: &[&str]) -> FileBundle {
    FileBundle {
        path: path.into(),
        outcome: FileOutcome::Indexed,
        nodes: ids.iter().map(|id| node(id, path)).collect(),
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors: Vec::new(),
        text: None,
    }
}

fn node(id: &str, path: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: id.into(),
        qualified_name: id.into(),
        file_path: path.into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

#[test]
fn a_cold_build_writes_its_bundles_in_one_cold_batch_and_a_rebuild_in_one_normal_batch() {
    let bundles = [bundle("a.rs", &["a1", "a2"]), bundle("b.rs", &["b1"])];
    let rows = [
        ("streamed (not held): normal write_batch", false, "write_batch"),
        ("held flush: write_cold_batch", true, "write_cold_batch"),
    ];
    for (row, held, expected) in rows {
        let store = StandIn::default();
        write_bundles_for(&store, held, &bundles).unwrap();
        let ids = vec!["a1".to_string(), "a2".to_string(), "b1".to_string()];
        assert_eq!(store.calls.into_inner(), vec![(expected, ids)], "row: {row}");
    }
}
