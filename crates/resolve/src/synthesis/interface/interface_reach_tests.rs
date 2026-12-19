use crate::synthesis::{assert_layer_matches_full, layer_synthesis, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn layer_interface_dispatch_reaches_promoted_method_in_another_file() {
    let mut graph = Fixture::default();
    for (id, path, kind, name) in [
        ("I", "i.go", NodeKind::Interface, "I"),
        ("I::M", "i.go", NodeKind::Method, "M"),
        ("I::N", "i.go", NodeKind::Method, "N"),
        ("S", "s.go", NodeKind::Struct, "S"),
        ("S::M", "method.go", NodeKind::Method, "M"),
        ("T", "t.go", NodeKind::Struct, "T"),
        ("T::N", "t.go", NodeKind::Method, "N"),
    ] {
        graph.ctx.add_file(path, "");
        graph.ctx.add_node(node(id, kind, name, id, path, Language::Go, 1));
    }
    for (owner, method) in [("I", "I::M"), ("I", "I::N"), ("S", "S::M"), ("T", "T::N")] {
        graph.connect(owner, method, EdgeKind::Contains);
    }
    graph.connect("T", "S", EdgeKind::Extends);
    for (path, expected) in [
        ("method.go", vec![("I::M", "S::M")]),
        ("i.go", vec![("T", "I"), ("I::N", "T::N"), ("I::M", "S::M")]),
    ] {
        let result = layer_synthesis(&graph, &graph.ctx, &[path.to_owned()].into(), &Default::default());
        let pairs: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, expected, "{path}");
        assert_layer_matches_full(&graph, &[path]);
    }
}
