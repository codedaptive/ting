// codechi:test rit
//! Go's selector rule for promoted methods (fork 4fdda779, callback-synthesizer.ts:1632-1738).

use super::go_promotions::go_promotions;
use crate::synthesis::StoreSynthesisGraph;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store::StoreBatch;

/// A Go node `id` in `file` at `line`.
pub(super) fn go(id: &str, kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    node(id, kind, name, id, file, Language::Go, line)
}

/// An edge `source` to `target` declared at `line`.
pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, line: u32) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line: Some(line), column: None, provenance: None }
}

/// A store holding `nodes` and `edges`.
pub(super) fn seed(nodes: &[Node], edges: &[Edge]) -> TempStore {
    let temp = TempStore::new("go-promotions");
    temp.store.write_batch(&StoreBatch { nodes, edges, ..StoreBatch::default() }).unwrap();
    temp
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn a_unique_struct_provider_at_the_shallowest_depth_is_promoted_with_its_embedding_line() {
        // Struct S embeds each listed type (lines 3, 4, ...), each of which declares `Close`.
        for (embedded, expected) in [
            (&[("T", NodeKind::Struct)][..], Some((vec!["T.Close"], 3))),
            (&[("A", NodeKind::Struct), ("B", NodeKind::Struct)][..], None),
            (&[("I", NodeKind::Interface)][..], None),
        ] {
            let mut nodes = vec![go("S", NodeKind::Struct, "S", "s.go", 1)];
            let mut edges = Vec::new();
            for ((id, kind), line) in embedded.iter().zip(3..) {
                let method = format!("{id}.Close");
                nodes.extend([go(id, *kind, id, "t.go", 1), go(&method, NodeKind::Method, "Close", "t.go", 5)]);
                edges.extend([edge("S", id, EdgeKind::Extends, line), edge(id, &method, EdgeKind::Contains, 5)]);
            }
            let temp = seed(&nodes, &edges);
            let graph = StoreSynthesisGraph::new(&temp.store);
            let found = go_promotions(&graph)("S", "Close")
                .map(|(methods, line)| (methods.into_iter().map(|m| m.id).collect::<Vec<_>>(), line));
            assert_eq!(found, expected.map(|(ids, line)| (ids.into_iter().map(String::from).collect(), line)), "{embedded:?}");
            assert!(graph.take_error().is_none());
        }
    }
}
