//! Each SvelteKit `+page.svelte` route to the component of its own file (4fdda779 sveltekit-synthesizer.ts:122-163).
//!
//! A SvelteKit route is derived from the file's path and its component has no name of its own (every page's component
//! is `+page`), so the two are joined here by file: the route then reads as rooted at the page that renders when a
//! navigation lands there.

use resolve_framework_sveltekit_router::sveltekit_table;
use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Node, NodeKind, Provenance};

/// One `calls` edge per distinct page of every app's exact routes (first-seen order), to the first `component` node
/// in the page's file; a page whose file has none gets no edge (sveltekit-synthesizer.ts:142-163).
pub fn sveltekit_page_component_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let table = sveltekit_table(ctx);
    // The fork's `Set<Node>`: an optional route serves two addresses with the same node, which is drawn once (:148).
    let mut pages: Vec<&Node> = Vec::new();
    for page in table.by_root.values().flat_map(|routes| routes.exact.values()) {
        if pages.iter().all(|seen| seen.id != page.id) {
            pages.push(page);
        }
    }
    pages
        .into_iter()
        .filter_map(|page| {
            let component =
                ctx.get_nodes_in_file(&page.file_path).into_iter().find(|n| n.kind == NodeKind::Component)?;
            Some(Edge {
                source: page.id.clone(),
                target: component.id,
                kind: EdgeKind::Calls,
                line: Some(component.start_line),
                column: None,
                provenance: Some(Provenance::Heuristic),
                metadata: Some(serde_json::Map::from_iter([
                    ("synthesizedBy".into(), "sveltekit-page".into()),
                    ("registeredAt".into(), page.file_path.clone().into()),
                ])),
            })
        })
        .collect()
}
