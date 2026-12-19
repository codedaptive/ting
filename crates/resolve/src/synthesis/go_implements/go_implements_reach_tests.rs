use crate::synthesis::{assert_layer_matches_full, layer_synthesis, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn layer_go_implements_reaches_direct_and_embedded_candidates() {
    let mut graph = Fixture::default();
    for (id, path, kind) in [
        ("I", "i.go", NodeKind::Interface),
        ("J", "j.go", NodeKind::Interface),
        ("S", "s.go", NodeKind::Struct),
        ("T", "t.go", NodeKind::Struct),
    ] {
        graph.ctx.add_file(path, "");
        graph.ctx.add_node(node(id, kind, id, id, path, Language::Go, 1));
        if matches!(id, "I" | "S") {
            let method = format!("{id}::M");
            graph.ctx.add_node(node(&method, NodeKind::Method, "M", &method, path, Language::Go, 2));
            graph.connect(id, &method, EdgeKind::Contains);
        }
    }
    graph.connect("T", "S", EdgeKind::Extends);
    graph.connect("J", "I", EdgeKind::Extends);
    for (path, expected) in [
        ("i.go", vec![("S", "I"), ("T", "I"), ("I::M", "S::M")]),
        ("j.go", vec![("S", "J"), ("T", "J")]),
        ("s.go", vec![("S", "I"), ("S", "J"), ("I::M", "S::M")]),
        ("t.go", vec![("T", "I"), ("T", "J")]),
    ] {
        let result = layer_synthesis(&graph, &graph.ctx, &[path.to_owned()].into(), &Default::default());
        let pairs: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, expected, "{path}");
        assert_layer_matches_full(&graph, &[path]);
    }
}
