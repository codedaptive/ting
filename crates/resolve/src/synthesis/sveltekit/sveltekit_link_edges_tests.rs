// codechi:test rit
use std::collections::BTreeSet;

use super::sveltekit_link_edges;
use crate::synthesis::SynthesisGraph;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

struct EmptyGraph;

impl SynthesisGraph for EmptyGraph {
    fn nodes_of_kind(&self, _: NodeKind) -> Vec<Node> { vec![] }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn node_by_id(&self, _: &str) -> Option<Node> { None }
    fn nodes_by_name(&self, _: &str) -> Vec<Node> { vec![] }
    fn file_languages(&self) -> BTreeSet<Language> { BTreeSet::new() }
}

fn add_page(ctx: &mut MemoryContext, file: &str, path: &str) {
    ctx.add_file(file, "");
    ctx.add_node(node(&format!("route:{file}:{path}:1"), NodeKind::Route, path, path, file, Language::Svelte, 1));
}

fn add_component(ctx: &mut MemoryContext, file: &str, source: &str) {
    ctx.add_file(file, source);
    let mut component = node("component", NodeKind::Component, "Component", "Component", file, Language::Svelte, 1);
    component.end_line = 100;
    ctx.add_node(component);
}

#[test]
fn zut_literal_link_has_exact_navigation_edge_fields() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<nav>\n  <a href=\"/login\">Login</a>\n</nav>");
    assert_eq!(sveltekit_link_edges(&EmptyGraph, &ctx), vec![Edge {
        source: "component".into(), target: "route:src/routes/login/+page.svelte:/login:1".into(),
        kind: EdgeKind::Navigates, line: Some(2), column: None, provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "sveltekit-link".into()),
            ("href".into(), "/login".into()),
            ("navMethod".into(), "a".into()),
            ("registeredAt".into(), "src/lib/Menu.svelte:2".into()),
        ])),
    }]);
}

#[test]
fn zut_quoted_svelte_interpolation_reaches_dynamic_profile_route() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/profile/@[user]/+page.svelte", "/profile/@:user");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a class=\"x\" href='/profile/@{user.username}'>Profile</a>");
    let edges = sveltekit_link_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, "component");
    assert_eq!(edges[0].target, "route:src/routes/profile/@[user]/+page.svelte:/profile/@:user:1");
    assert_eq!(edges[0].metadata.as_ref().unwrap()["href"], "/profile/@${…}");
}

#[test]
fn zut_bound_template_reaches_dynamic_article_route() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/article/[slug]/+page.svelte", "/article/:slug");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a href={`/article/${slug}`}>Article</a>");
    let edges = sveltekit_link_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, "component");
    assert_eq!(edges[0].target, "route:src/routes/article/[slug]/+page.svelte:/article/:slug:1");
    assert_eq!(edges[0].metadata.as_ref().unwrap()["href"], "/article/${…}");
}

#[test]
fn zut_external_and_hash_links_produce_no_edges() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a href=\"https://x\">External</a><a href=\"#hash\">Hash</a>");
    assert!(sveltekit_link_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_unserved_path_produces_no_edge() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a href=\"/missing\">Missing</a>");
    assert!(sveltekit_link_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_repeated_component_to_page_pair_is_emitted_once() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a href=\"/login\">One</a>\n<a href=\"/login\">Two</a>");
    let edges = sveltekit_link_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, "component");
    assert_eq!(edges[0].target, "route:src/routes/login/+page.svelte:/login:1");
    assert_eq!(edges[0].line, Some(1));
}

#[test]
fn zut_test_path_is_skipped() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/__tests__/Menu.svelte", "<a href=\"/login\">Login</a>");
    assert!(sveltekit_link_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_file_without_href_produces_no_edge() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_component(&mut ctx, "src/lib/Menu.svelte", "<a>Login</a>");
    assert!(sveltekit_link_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_component_is_limited_to_first_24_distinct_page_links() {
    let mut ctx = MemoryContext::default();
    let mut source = String::new();
    for i in 0..25 {
        add_page(&mut ctx, &format!("src/routes/p{i}/+page.svelte"), &format!("/p{i}"));
        source.push_str(&format!("<a href=\"/p{i}\">Link</a>"));
    }
    add_component(&mut ctx, "src/lib/Menu.svelte", &source);
    let edges = sveltekit_link_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.len(), 24);
    assert_eq!(edges.iter().map(|edge| edge.target.clone()).collect::<Vec<_>>(),
        (0..24).map(|i| format!("route:src/routes/p{i}/+page.svelte:/p{i}:1")).collect::<Vec<_>>());
}
