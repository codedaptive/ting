use super::sveltekit_link_edges;
use crate::synthesis::layer_fixture_tests::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_layer_path_reach_sveltekit_link() {
    for link in [r#"<a href="/login">"#, "<a href='/login'>"] {
        let mut graph = Fixture::default();
        let menu = "src/lib/Menu.svelte";
        let page = "src/routes/login/+page.svelte";
        let route = "route:src/routes/login/+page.svelte:/login:1";
        graph.ctx.add_file(menu, link);
        graph.ctx.add_file(page, "");
        graph.ctx.add_node(node("menu", NodeKind::Component, "Menu", "Menu", menu, Language::Svelte, 1));
        graph.ctx.add_node(node(route, NodeKind::Route, "/login", "/login", page, Language::Svelte, 1));
        let edges = sveltekit_link_edges(&graph, &graph.ctx);
        let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, [("menu", route)], "{link}");
        assert_layer_matches_full(&graph, &[menu]);
    }
}
