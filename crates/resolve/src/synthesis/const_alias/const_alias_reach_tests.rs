use super::const_alias_edges;
use crate::synthesis::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn js_layer_reach_keeps_the_live_value_chain_from_either_end() {
    let mut graph = Fixture::default();
    for (path, name, kind, text, signature) in [
        ("src/a.ts", "first", NodeKind::Constant, "import { middle } from './b';\nexport const first = middle;", Some("= middle")),
        ("src/b.ts", "middle", NodeKind::Variable, "import { run } from './c';\nexport let middle = run;", Some("= run")),
        ("src/c.ts", "run", NodeKind::Function, "\nexport function run() {}", None),
    ] {
        graph.ctx.add_file(path, text);
        graph.ctx.add_node(node(path, NodeKind::File, path, path, path, Language::Typescript, 1));
        let mut binding = node(name, kind, name, name, path, Language::Typescript, 2);
        binding.is_exported = Some(true);
        binding.signature = signature.map(String::from);
        graph.ctx.add_node(binding);
    }
    graph.connect("src/a.ts", "middle", EdgeKind::Imports);
    graph.connect("src/b.ts", "run", EdgeKind::Imports);
    let edges = const_alias_edges(&graph, &graph.ctx);
    let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
    assert_eq!(pairs, [("first", "middle"), ("middle", "run")]);
    for held in ["src/a.ts", "src/b.ts", "src/c.ts"] {
        assert_layer_matches_full(&graph, &[held]);
    }
}
