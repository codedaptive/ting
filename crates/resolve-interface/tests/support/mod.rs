//! Go's selector rule for promoted methods (fork 4fdda779, callback-synthesizer.ts:1632-1738).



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
