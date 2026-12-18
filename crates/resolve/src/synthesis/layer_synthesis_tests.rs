use std::collections::BTreeSet;

use super::scoped_synthesis_graph_tests::Fixture;
use super::{layer_synthesis, synth_passes, synthesize_callback_edges, SynthesisGraph};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn interface_dispatch_matches_full_synthesis_at_held_endpoints() {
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
    let full = synthesize_callback_edges(&graph, &graph.ctx, synth_passes());
    for (path, expected, inputs) in [
        ("c.ts", vec![("I.m", "C.m")], vec!["c.ts"]),
        ("i.ts", vec![("I.m", "C.m"), ("I.m", "D.m")], vec!["i.ts"]),
        ("gone.ts", vec![], vec![]),
    ] {
        let (edges, files) = layer_synthesis(&graph, &graph.ctx, &BTreeSet::from([path.into()]));
        let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, expected, "{path}");
        assert_eq!(files, inputs, "{path}");
        let subset: Vec<_> = full
            .iter()
            .filter(|edge| {
                [&edge.source, &edge.target].iter().any(|id| {
                    graph.node_by_id(id).unwrap().file_path == path
                })
            })
            .collect();
        assert_eq!(edges.iter().collect::<Vec<_>>(), subset, "{path}");
    }
}
