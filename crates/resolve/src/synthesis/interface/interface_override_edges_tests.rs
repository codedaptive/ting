// codechi:test zit
//! Go's rules in interface dispatch (fork 4fdda779, callback-synthesizer.ts:1798-1886).

use super::go_promotions_tests::{edge, go, seed};
use super::interface_override_edges::interface_override_edges;
use crate::synthesis::StoreSynthesisGraph;
use ::resolve_base::context::MemoryContext;
use ::shared::{EdgeKind, NodeKind, Provenance};

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn go_types_pair_by_method_key_through_interfaces_only() {
        use EdgeKind::{Extends, Implements};
        use NodeKind::{Interface, Struct, TypeAlias};
        // (types (id, kind, file), methods (owner, name), supertype edge (from, to, kind, heuristic), expected pairs)
        for (types, methods, sup, expected) in [
            (
                [("S", Struct, "s.go"), ("I", Interface, "i.go")],
                [("S", "Run"), ("I", "Run")],
                ("S", "I", Implements, true),
                vec![("I.Run", "S.Run")],
            ),
            ([("S", Struct, "s.go"), ("T", Struct, "t.go")], [("S", "Run"), ("T", "Run")], ("S", "T", Extends, false), vec![]),
            (
                [("S", Struct, "b/s.go"), ("I", Interface, "a/i.go")],
                [("S", "close"), ("I", "close")],
                ("S", "I", Implements, true),
                vec![],
            ),
            (
                [("H", TypeAlias, "h.go"), ("I", Interface, "i.go")],
                [("H", "ServeHTTP"), ("I", "ServeHTTP")],
                ("H", "I", Implements, false),
                vec![("I.ServeHTTP", "H.ServeHTTP")],
            ),
        ] {
            let file_of = |owner: &str| types.iter().find(|t| t.0 == owner).unwrap().2;
            let mut nodes: Vec<_> = types.iter().map(|&(id, kind, file)| go(id, kind, id, file, 1)).collect();
            let mut edges = Vec::new();
            for (owner, name) in methods {
                let id = format!("{owner}.{name}");
                nodes.push(go(&id, NodeKind::Method, name, file_of(owner), 2));
                edges.push(edge(owner, &id, EdgeKind::Contains, 2));
            }
            let mut supertype = edge(sup.0, sup.1, sup.2, 1);
            supertype.provenance = sup.3.then_some(Provenance::Heuristic);
            edges.push(supertype);
            let temp = seed(&nodes, &edges);
            let graph = StoreSynthesisGraph::new(&temp.store);
            let result = interface_override_edges(&graph, &MemoryContext::default());
            let pairs: Vec<_> = result.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
            assert_eq!(pairs, expected, "{types:?}");
            assert!(graph.take_error().is_none());
        }
    }
}
