use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};
use resolve_sveltekit::sveltekit_load_edges;
use resolve_synthesis_graph::SynthesisGraph;
use std::collections::BTreeSet;

struct EmptyGraph;

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, name: &str, file: &str, line: u32) {
    let language = if file.ends_with(".svelte") { Language::Svelte } else { Language::Javascript };
    ctx.add_node(node(id, kind, name, name, file, language, line));
}

impl SynthesisGraph for EmptyGraph {
    fn nodes_of_kind(&self, _: NodeKind) -> Vec<Node> { vec![] }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn node_by_id(&self, _: &str) -> Option<Node> { None }
    fn nodes_by_name(&self, _: &str) -> Vec<Node> { vec![] }
    fn file_languages(&self) -> BTreeSet<Language> { BTreeSet::new() }
}

#[test]
fn page_links_to_server_load_with_exact_edge_fields() {
    // 4fdda779 callback-synthesizer.ts:3713-3717,3719-3739
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/routes/+page.svelte", "");
    ctx.add_file("src/routes/+page.server.js", "");
    add(&mut ctx, "page", NodeKind::Component, "Page", "src/routes/+page.svelte", 7);
    add(&mut ctx, "load", NodeKind::Function, "load", "src/routes/+page.server.js", 12);
    let edges = sveltekit_load_edges(&EmptyGraph, &ctx);
    assert_eq!(edges, vec![Edge {
        source: "page".into(), target: "load".into(), kind: EdgeKind::Calls,
        line: Some(7), column: None, provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "sveltekit-load".into()),
            ("via".into(), "load".into()),
            ("registeredAt".into(), "src/routes/+page.server.js:12".into()),
        ])),
    }]);
    assert_eq!(edges[0].metadata.as_ref().unwrap().keys().map(String::as_str).collect::<Vec<_>>(),
        ["synthesizedBy", "via", "registeredAt"]);
}

#[test]
fn actions_and_all_functions_and_methods_but_not_other_variables_are_linked() {
    // 4fdda779 callback-synthesizer.ts:3722-3728
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/routes/+page.svelte", "");
    ctx.add_file("src/routes/+page.server.js", "");
    add(&mut ctx, "page", NodeKind::Component, "Page", "src/routes/+page.svelte", 1);
    let loader = "src/routes/+page.server.js";
    add(&mut ctx, "actions", NodeKind::Constant, "actions", loader, 2);
    add(&mut ctx, "default", NodeKind::Function, "default", loader, 3);
    add(&mut ctx, "logout", NodeKind::Method, "logout", loader, 4);
    add(&mut ctx, "x", NodeKind::Variable, "x", loader, 5);
    add(&mut ctx, "named_load", NodeKind::Variable, "load", loader, 6);
    add(&mut ctx, "named_class", NodeKind::Class, "actions", loader, 7);
    let edges = sveltekit_load_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.iter().map(|e| e.target.as_str()).collect::<Vec<_>>(),
        ["actions", "default", "logout", "named_load"]);
}

#[test]
fn all_loader_extensions_are_linked_in_contract_order() {
    // 4fdda779 callback-synthesizer.ts:3719-3722
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/routes/+page.svelte", "");
    add(&mut ctx, "page", NodeKind::Component, "Page", "src/routes/+page.svelte", 1);
    for (path, id) in [
        ("src/routes/+page.js", "js"),
        ("src/routes/+page.ts", "ts"),
        ("src/routes/+page.server.js", "server_js"),
        ("src/routes/+page.server.ts", "server_ts"),
    ] {
        ctx.add_file(path, "");
        add(&mut ctx, id, NodeKind::Function, "load", path, 2);
    }
    let edges = sveltekit_load_edges(&EmptyGraph, &ctx);
    assert_eq!(edges.iter().map(|e| e.target.as_str()).collect::<Vec<_>>(),
        ["server_ts", "server_js", "ts", "js"]);
}

#[test]
fn loader_absent_from_index_is_skipped_even_with_nodes_and_disk_file() {
    // 4fdda779 callback-synthesizer.ts:3708,3720-3722
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/routes/+page.svelte", "");
    ctx.add_disk_file("src/routes/+page.js", "");
    add(&mut ctx, "page", NodeKind::Component, "Page", "src/routes/+page.svelte", 1);
    add(&mut ctx, "load", NodeKind::Function, "load", "src/routes/+page.js", 2);
    assert!(sveltekit_load_edges(&EmptyGraph, &ctx).is_empty());
}
