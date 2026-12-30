// codechi:test rit
//! The synthesis view borrows the supplied Store (fork 4fdda779, callback-synthesizer.ts).

use super::StoreSynthesisGraph;
use ::resolve_base::test_support::TempStore;

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn the_graph_holds_a_borrow_of_its_store() {
    let temp = TempStore::new("synthesis-store-borrow");
    let graph = StoreSynthesisGraph::new(&temp.store);
    assert!(std::ptr::eq(graph.store, &temp.store));
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_failed_references_from_nodes_reads_failed_rows_of_the_asked_nodes_and_kinds() {
        use crate::synthesis::SynthesisGraph;
        use ::shared::{EdgeKind, Language, ReferenceKind, UnresolvedReference};
        use ::store::StoreBatch;
        let row = |from: &str, name: &str, kind: EdgeKind, line: u32| UnresolvedReference {
            from_node_id: from.into(),
            reference_name: name.into(),
            reference_kind: ReferenceKind::Edge(kind),
            line,
            column: 0,
            file_path: Some(format!("{from}.go")),
            language: Some(Language::Go),
            candidates: None,
            row_id: None,
            ..Default::default()
        };
        let temp = TempStore::new("synthesis-failed-from-nodes");
        let references = [
            row("b", "Base", EdgeKind::Extends, 10),
            row("a", "Iface", EdgeKind::Implements, 20),
            row("a", "Alpha", EdgeKind::Extends, 30),
            row("a", "call", EdgeKind::Calls, 40),
            row("c", "Other", EdgeKind::Extends, 50),
            row("a", "Pending", EdgeKind::Extends, 60),
        ];
        temp.store
            .write_batch(&StoreBatch { references: &references, ..StoreBatch::default() })
            .unwrap();
        let pending = temp.store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(temp.store.park_references(&pending[..5], &::store::HideCauses::new()).unwrap(), 5);
        let graph = StoreSynthesisGraph::new(&temp.store);

        let kinds = [ReferenceKind::Edge(EdgeKind::Implements), ReferenceKind::Edge(EdgeKind::Extends)];
        let found = graph.failed_references_from_nodes(&["b", "a"], &kinds);
        assert_eq!(
            found.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.line)).collect::<Vec<_>>(),
            [("a", "Iface", 20), ("a", "Alpha", 30), ("b", "Base", 10)]
        );
        assert!(graph.take_error().is_none());
    }
}
