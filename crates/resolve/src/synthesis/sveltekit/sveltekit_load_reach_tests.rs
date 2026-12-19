use super::sveltekit_load_edges;
use crate::synthesis::layer_fixture_tests::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_layer_path_reach_sveltekit_load() {
    for (component, loader) in [
        ("src/+page.svelte", "src/+page.server.ts"),
        ("src/+layout.svelte", "src/+layout.server.js"),
        ("src/+layout.svelte", "src/+layout.ts"),
        ("src/+page.svelte", "src/+page.js"),
    ] {
        let mut graph = Fixture::default();
        graph.ctx.add_file(component, "");
        graph.ctx.add_file(loader, "");
        graph.ctx.add_node(node("page", NodeKind::Component, "Page", "Page", component, Language::Svelte, 1));
        graph.ctx.add_node(node("hook", NodeKind::Function, "load", "load", loader, Language::Javascript, 1));
        let edges = sveltekit_load_edges(&graph, &graph.ctx);
        let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, [("page", "hook")], "{loader}");
        assert_layer_matches_full(&graph, &[loader]);
        assert_layer_matches_full(&graph, &[component]);
    }
}
