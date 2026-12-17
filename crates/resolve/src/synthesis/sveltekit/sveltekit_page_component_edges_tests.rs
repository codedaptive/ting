// codechi:test rit
use std::collections::BTreeSet;

use super::sveltekit_page_component_edges;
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

fn add_component(ctx: &mut MemoryContext, file: &str, id: &str, line: u32) {
    ctx.add_node(node(id, NodeKind::Component, id, id, file, Language::Svelte, line));
}

#[test]
fn zut_page_calls_first_component_with_exact_edge_fields() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/login/+page.svelte";
    add_page(&mut ctx, file, "/login");
    add_component(&mut ctx, file, "first", 8);
    add_component(&mut ctx, file, "second", 2);
    assert_eq!(sveltekit_page_component_edges(&EmptyGraph, &ctx), vec![Edge {
        source: "route:src/routes/login/+page.svelte:/login:1".into(),
        target: "first".into(), kind: EdgeKind::Calls, line: Some(8), column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "sveltekit-page".into()),
            ("registeredAt".into(), "src/routes/login/+page.svelte".into()),
        ])),
    }]);
}

#[test]
fn zut_page_without_component_produces_no_edge() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    assert!(sveltekit_page_component_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_no_route_nodes_produces_no_edge() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/login/+page.svelte";
    ctx.add_file(file, "");
    add_component(&mut ctx, file, "page", 1);
    assert!(sveltekit_page_component_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_rest_route_produces_no_edge() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/[...rest]/+page.svelte";
    add_page(&mut ctx, file, "/*rest");
    add_component(&mut ctx, file, "page", 1);
    assert!(sveltekit_page_component_edges(&EmptyGraph, &ctx).is_empty());
}

#[test]
fn zut_optional_route_with_two_addresses_calls_its_component_once() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/a/[[b]]/+page.svelte";
    add_page(&mut ctx, file, "/a/:b?");
    add_component(&mut ctx, file, "page", 4);
    let edges = sveltekit_page_component_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, "route:src/routes/a/[[b]]/+page.svelte:/a/:b?:1");
    assert_eq!(edges[0].target, "page");
}
