use super::jsx_child_edges;
use crate::synthesis::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn js_layer_reach_follows_a_renamed_child_through_a_barrel() {
    let mut graph = Fixture::default();
    let parent = "src/parent.jsx";
    let barrel = "src/index.jsx";
    let child = "src/child.jsx";
    for (path, text) in [
        (parent, "import View from './index';\nfunction Parent() { return <View />; }"),
        (barrel, "export { default } from './child';"),
        (child, "export default function Child() {}"),
    ] {
        graph.ctx.add_file(path, text);
        graph.ctx.add_node(node(path, NodeKind::File, path, path, path, Language::Jsx, 1));
    }
    for (name, path, line) in [("Parent", parent, 2), ("Child", child, 1)] {
        let mut function = node(name, NodeKind::Function, name, name, path, Language::Jsx, line);
        function.end_line = line;
        graph.ctx.add_node(function);
    }
    graph.connect(parent, barrel, EdgeKind::Imports);
    graph.connect(barrel, child, EdgeKind::Imports);
    let edges = jsx_child_edges(&graph, &graph.ctx);
    let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
    assert_eq!(pairs, [("Parent", "Child")]);
    for held in [child, parent] {
        assert_layer_matches_full(&graph, &[held]);
    }
}
