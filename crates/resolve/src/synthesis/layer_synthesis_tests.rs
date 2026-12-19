use std::collections::BTreeSet;

use super::{assert_layer_matches_full, layer_synthesis, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

fn interface_fixture() -> Fixture {
    let mut graph = Fixture::default();
    for (id, path, kind, text) in [
        ("I", "i.ts", NodeKind::Interface, "interface I { m(): void }"),
        ("C", "c.ts", NodeKind::Class, "class C implements I { m() {} }"),
        ("D", "d.ts", NodeKind::Class, "class D implements I { m() {} }"),
    ] {
        graph.ctx.add_file(path, text);
        graph.ctx.add_node(node(id, kind, id, id, path, Language::Typescript, 1));
        let method = format!("{id}.m");
        graph.ctx.add_node(node(
            &method, NodeKind::Method, "m", &method, path, Language::Typescript, 1,
        ));
        graph.connect(id, &method, EdgeKind::Contains);
    }
    graph.connect("C", "I", EdgeKind::Implements);
    graph.connect("D", "I", EdgeKind::Implements);
    graph.connect("C.m", "D", EdgeKind::Calls);
    graph
}

#[test]
fn interface_dispatch_matches_full_synthesis_at_held_endpoints() {
    let graph = interface_fixture();
    for (path, expected, inputs) in [
        ("c.ts", vec![("I.m", "C.m")], vec!["c.ts"]),
        ("i.ts", vec![("I.m", "C.m"), ("I.m", "D.m")], vec!["i.ts"]),
        ("gone.ts", vec![], vec![]),
    ] {
        let result = layer_synthesis(&graph, &graph.ctx, &BTreeSet::from([path.into()]));
        let pairs: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, expected, "{path}");
        assert_eq!(result.inputs, inputs, "{path}");
        assert_layer_matches_full(&graph, &[path]);
        if path == "i.ts" {
            assert_eq!(result.unheld_inputs, BTreeSet::from(["c.ts".into(), "d.ts".into()]));
        }
    }
}

#[test]
fn records_unheld_end_of_interface_dispatch() {
    let graph = interface_fixture();
    let result = layer_synthesis(&graph, &graph.ctx, &BTreeSet::from(["c.ts".into()]));
    assert_eq!(result.unheld_inputs, BTreeSet::from(["i.ts".into()]));
    assert_layer_matches_full(&graph, &["c.ts"]);
}

#[test]
fn go_prerequisite_keeps_mock_method() {
    let mut graph = Fixture::default();
    let owner = "__mocks__/owner.go";
    let method = "__mocks__/method.go";
    graph.ctx.add_file(owner, "type T struct {}");
    graph.ctx.add_file(method, "func (t T) M() {}");
    graph.ctx.add_node(node("T", NodeKind::Struct, "T", "T", owner, Language::Go, 1));
    graph.ctx.add_node(node("M", NodeKind::Method, "M", "T::M", method, Language::Go, 1));
    let result = layer_synthesis(&graph, &graph.ctx, &BTreeSet::from([method.into()]));
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == "T" && e.target == "M"));
    assert_layer_matches_full(&graph, &[method]);
}
