use super::{keeps_mock_edge, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn layer_mock_filter_keeps_tests_and_non_mock_targets() {
    let mut graph = Fixture::default();
    for (id, path) in [("prod", "src/a.ts"), ("test", "src/a.test.ts"), ("mock", "__mocks__/b.ts")] {
        graph.ctx.add_file(path, "");
        graph.ctx.add_node(node(id, NodeKind::Function, id, id, path, Language::Typescript, 1));
    }
    for (source, target, expected) in [
        ("prod", "mock", false),
        ("test", "mock", true),
        ("prod", "test", true),
        ("prod", "missing", true),
        ("missing", "mock", true),
    ] {
        graph.connect(source, target, EdgeKind::Calls);
        assert_eq!(keeps_mock_edge(&graph.ctx, graph.edges.last().unwrap()), expected, "{source} > {target}");
    }
}
