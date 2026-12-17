//! Interface dispatch edges (4fdda779, callback-synthesizer.ts:1740-1921).

use std::collections::HashSet;

use crate::go_promoted_edges::go_promoted_edges;
use crate::interface_base_methods::interface_base_methods;
use crate::interface_method_edges::interface_method_edges;
use crate::method_key::method_key;
use resolve_synthesis_graph::{MAX_CALLBACKS_PER_CHANNEL, SynthesisGraph};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

/// Bridge base declarations to their concrete overrides (4fdda779:1798-1921): classes, structs and unions, then Go
/// defined types (`type HandlerFunc func(…)`, a Go `type_alias`). A Go type's supertype edge pairs only into an
/// interface, since an edge to a struct or defined type is an embedding. A Go struct that satisfies an interface by
/// a synthesized edge also reaches the methods its embeddings promote, after the loop, from the budget its direct
/// pairs left.
pub fn interface_override_edges(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
) -> Vec<Edge> {
    let mut methods_of = interface_base_methods(graph);
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    let mut promoted = Vec::new();
    let go_aliases = graph
        .nodes_of_kind(NodeKind::TypeAlias)
        .into_iter()
        .filter(|node| node.language == Language::Go);
    let concretes = [NodeKind::Class, NodeKind::Struct, NodeKind::Union]
        .into_iter()
        .flat_map(|kind| graph.nodes_of_kind(kind))
        .chain(go_aliases);
    for cls in concretes {
        let sups = graph.edges_out(&cls.id, &[EdgeKind::Implements, EdgeKind::Extends]);
        if sups.is_empty() {
            continue;
        }
        let impl_methods: Vec<_> = methods_of(&cls)
            .into_iter()
            .filter(|method| iface_language(method.language))
            .collect();
        // A Go struct may satisfy a synthesized interface with promoted methods alone (4fdda779:1819-1823).
        let go_struct = cls.language == Language::Go && cls.kind == NodeKind::Struct;
        if impl_methods.is_empty() && !(go_struct && sups.iter().any(synthesized)) {
            continue;
        }
        for sup in sups {
            let Some(base) = graph.node_by_id(&sup.target) else {
                continue;
            };
            if pairs_nothing(&cls, &base) {
                continue;
            }
            let base_methods = methods_of(&base);
            let key = method_key(&base);
            let added = interface_method_edges(&base_methods, &impl_methods, key, ctx, &mut seen);
            if go_struct && synthesized(&sup) && base.kind == NodeKind::Interface && added.len() < MAX_CALLBACKS_PER_CHANNEL {
                let unmatched = unmatched(base_methods, &impl_methods, key);
                if !unmatched.is_empty() {
                    promoted.push((cls.clone(), unmatched, MAX_CALLBACKS_PER_CHANNEL - added.len()));
                }
            }
            edges.extend(added);
        }
    }
    edges.extend(go_promoted_edges(graph, &promoted, &mut seen));
    edges
}

/// go-implements' edges are the heuristic ones (4fdda779:1823, :1833).
fn synthesized(sup: &Edge) -> bool {
    sup.provenance == Some(Provenance::Heuristic)
}

/// A self edge, a base outside the nominal languages, or a Go embedding (4fdda779:1826-1832).
fn pairs_nothing(cls: &Node, base: &Node) -> bool {
    base.id == cls.id
        || !iface_language(base.language)
        || (cls.language == Language::Go && base.kind != NodeKind::Interface)
}

/// The base methods no implementation method shares a key with (4fdda779:1852-1858). Read only when the direct pairs
/// stayed under the cap, so every base method was visited.
fn unmatched(base_methods: Vec<Node>, impl_methods: &[Node], key: fn(&Node) -> String) -> Vec<Node> {
    let keys: HashSet<_> = impl_methods.iter().map(key).collect();
    base_methods
        .into_iter()
        .filter(|method| !keys.contains(&key(method)))
        .collect()
}

fn iface_language(language: Language) -> bool {
    // Explicit nominal-subtyping languages (4fdda779, callback-synthesizer.ts:859-862).
    matches!(
        language,
        Language::Java
            | Language::Kotlin
            | Language::Csharp
            | Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Swift
            | Language::Scala
            | Language::Go
            | Language::Rust
            | Language::Arkts
    )
}
