//! Cross-file Go method containment (fork 4fdda779, callback-synthesizer.ts:1484-1553).

use std::collections::HashSet;

use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind};

/// The owner kinds a Go method may hang under (4fdda779:1510).
const TYPE_KINDS: [NodeKind; 5] = [
    NodeKind::Struct,
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];

/// Link each Go method that has no type parent to the same-named type in its own directory, the Go package
/// (4fdda779:1506-1553). The first matching owner in `nodes_by_name` order wins, so build-tag and `_test.go`
/// variants of one type keep the fork's pick.
pub fn go_method_contains_edges(graph: &dyn SynthesisGraph, _ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for method in graph.nodes_of_kind(NodeKind::Method) {
        if method.language != Language::Go {
            continue;
        }
        // The receiver is the qualified name before its last `::` (4fdda779:1518-1525).
        let Some(receiver) = method
            .qualified_name
            .rfind("::")
            .filter(|&sep| sep > 0)
            .map(|sep| &method.qualified_name[..sep])
        else {
            continue;
        };
        if has_type_parent(graph, &method) {
            continue;
        }
        let dir = dir_of(&method.file_path);
        let Some(owner) = graph.nodes_by_name(receiver).into_iter().find(|node| {
            node.language == Language::Go && TYPE_KINDS.contains(&node.kind) && dir_of(&node.file_path) == dir
        }) else {
            continue;
        };
        if !seen.insert(format!("{}>{}", owner.id, method.id)) {
            continue;
        }
        edges.push(Edge {
            source: owner.id,
            target: method.id,
            kind: EdgeKind::Contains,
            metadata: Some(serde_json::Map::from_iter([(
                "synthesizedBy".to_owned(),
                "go-method-contains".into(),
            )])),
            line: Some(method.start_line),
            column: None,
            provenance: None,
        });
    }
    edges
}

/// Whether an incoming `contains` edge already comes from a type (the same-file case, 4fdda779:1527-1534).
fn has_type_parent(graph: &dyn SynthesisGraph, method: &Node) -> bool {
    graph.edges_in(&method.id, &[EdgeKind::Contains]).iter().any(|edge| {
        graph
            .node_by_id(&edge.source)
            .is_some_and(|source| TYPE_KINDS.contains(&source.kind))
    })
}

/// The fork's `dirOf` (4fdda779:1511-1514): the last separator is found after mapping `\` to `/`, but the slice is
/// of the original path, so `a\pkg\x.go` and `a/pkg/y.go` give unequal directories, as in the fork.
fn dir_of(path: &str) -> &str {
    path.replace('\\', "/").rfind('/').map_or("", |index| &path[..index])
}
