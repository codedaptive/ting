// codechi:test rit
use std::collections::HashMap;

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind as K;
use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::t_node;
use crate::graph::traversal::CallSiteDirection as D;
use crate::graph::traversal::GraphTraverser;

#[test]
fn call_site_rows_group_all_sites_by_caller() {
    let g = InMemoryGraph::new(
        ["log", "build", "once"].iter().map(|id| t_node(id, K::Function)).collect(),
        vec![
            edge("build", "log", E::Calls, Some(10)),
            edge("once", "log", E::Calls, Some(4)),
            edge("build", "log", E::Calls, Some(9)),
        ],
        vec![],
    );
    let rows = GraphTraverser::new(&g).get_call_sites("log", D::Callers);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].node.id, "build");
    assert!(!rows[0].recursive);
    assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(9), Some(10)]);
    assert_eq!(rows[1].node.id, "once");
    assert!(!rows[1].recursive);
    assert_eq!(rows[1].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
}

#[test]
fn call_site_self_call_is_recursive_in_both_directions() {
    let g = InMemoryGraph::new(
        vec![t_node("f", K::Function)],
        vec![edge("f", "f", E::Calls, Some(2))],
        vec![],
    );
    for direction in [D::Callers, D::Callees] {
        let rows = GraphTraverser::new(&g).get_call_sites("f", direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node.id, "f");
        assert!(rows[0].recursive);
        assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(2)]);
    }
}

// InMemoryGraph normally drops duplicates on insertion; this reader repeats its first edge on read.
struct RepeatedEdgeReader(InMemoryGraph);

macro_rules! delegate_reads {
    ($(fn $name:ident(&self $(, $arg:ident: $ty:ty)*) -> $result:ty;)+) => {
        $(fn $name(&self $(, $arg: $ty)*) -> $result {
            self.0.$name($($arg),*)
        })+
    };
}

impl GraphReader for RepeatedEdgeReader {
    delegate_reads! {
        fn node_by_id(&self, id: &str) -> Option<Node>;
        fn nodes_by_ids(&self, ids: &[String]) -> HashMap<String, Node>;
        fn outgoing_edges_from(&self, sources: &[String], kinds: &[E]) -> Vec<Edge>;
        fn incoming_edges_to(&self, targets: &[String], kinds: &[E]) -> Vec<Edge>;
        fn nodes_by_file(&self, file_path: &str) -> Vec<Node>;
        fn nodes_by_name(&self, name: &str) -> Vec<Node>;
        fn nodes_by_kind(&self, kind: K) -> Vec<Node>;
        fn all_files(&self) -> Vec<FileRecord>;
        fn has_files_of_language(&self, language: Language) -> bool;
        fn dependency_file_paths(&self, file_path: &str) -> Vec<String>;
        fn dependent_file_paths(&self, file_path: &str) -> Vec<String>;
        fn cobol_includes_by_member(&self, member: &str, limit: usize) -> Vec<Node>;
        fn cobol_files_by_stem(&self, member: &str) -> Vec<Node>;
        fn node_count(&self) -> usize;
        fn edge_count(&self) -> usize;
        fn node_count_by_kind(&self, kind: K) -> usize;
        fn edge_count_by_kind(&self, kind: E) -> usize;
    }

    fn incoming_edges(&self, target: &str, kinds: &[E]) -> Vec<Edge> {
        let mut edges = self.0.incoming_edges(target, kinds);
        if let Some(first) = edges.first().cloned() {
            edges.insert(0, first);
        }
        edges
    }

    fn outgoing_edges(&self, source: &str, kinds: &[E]) -> Vec<Edge> {
        let mut edges = self.0.outgoing_edges(source, kinds);
        if let Some(first) = edges.first().cloned() {
            edges.insert(0, first);
        }
        edges
    }
}

#[test]
fn call_site_exact_duplicate_is_dropped_but_distinct_columns_and_kinds_survive() {
    let mut other_column = edge("a", "b", E::Calls, Some(9));
    other_column.column = Some(2);
    let g = RepeatedEdgeReader(InMemoryGraph::new(
        vec![t_node("a", K::Function), t_node("b", K::Function)],
        vec![edge("a", "b", E::Calls, Some(9)), other_column, edge("a", "b", E::References, Some(9))],
        vec![],
    ));
    for (id, direction) in [("b", D::Callers), ("a", D::Callees)] {
        let rows = GraphTraverser::new(&g).get_call_sites(id, direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].edges.len(), 3);
        assert_eq!(rows[0].edges.iter().map(|e| (e.kind, e.line, e.column)).collect::<Vec<_>>(), [
            (E::Calls, Some(9), None),
            (E::Calls, Some(9), Some(2)),
            (E::References, Some(9), None),
        ]);
    }
}

#[test]
fn call_site_non_recursive_rows_match_depth_one_walks_in_order() {
    let ids = ["a", "b", "c", "d"];
    let g = InMemoryGraph::new(
        ids.iter().map(|id| t_node(id, K::Function)).collect(),
        vec![
            edge("a", "b", E::Calls, Some(10)),
            edge("a", "b", E::Calls, Some(9)),
            edge("c", "b", E::References, Some(3)),
            edge("c", "b", E::References, Some(4)),
            edge("d", "b", E::Instantiates, Some(5)),
            edge("b", "b", E::Calls, Some(2)),
            edge("b", "d", E::References, Some(7)),
            edge("a", "c", E::Contains, Some(1)),
        ],
        vec![],
    );
    let traverser = GraphTraverser::new(&g);
    for id in ids {
        for direction in [D::Callers, D::Callees] {
            let expected = match direction {
                D::Callers => traverser.get_callers(id, 1),
                D::Callees => traverser.get_callees(id, 1),
            }.into_iter().map(|row| (row.node.id, row.edge.line, row.edge.kind)).collect::<Vec<_>>();
            let actual = traverser.get_call_sites(id, direction).into_iter()
                .filter(|row| !row.recursive)
                .map(|row| (row.node.id, row.edges[0].line, row.edges[0].kind))
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "{id} {direction:?}");
        }
    }
}

#[test]
fn call_site_missing_neighbours_are_skipped_in_both_directions() {
    let g = InMemoryGraph::new(
        vec![t_node("f", K::Function), t_node("present", K::Function)],
        vec![
            edge("missing_in", "f", E::Calls, Some(1)),
            edge("present", "f", E::Calls, Some(2)),
            edge("f", "missing_out", E::Calls, Some(3)),
            edge("f", "present", E::Calls, Some(4)),
        ],
        vec![],
    );
    let traverser = GraphTraverser::new(&g);
    for (direction, line) in [(D::Callers, 2), (D::Callees, 4)] {
        let rows = traverser.get_call_sites("f", direction);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node.id, "present");
        assert_eq!(rows[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(line)]);
    }
    assert!(traverser.get_call_sites("isolated", D::Callers).is_empty());
    assert!(traverser.get_call_sites("isolated", D::Callees).is_empty());
}
