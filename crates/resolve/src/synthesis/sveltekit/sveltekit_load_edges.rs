use crate::synthesis::SynthesisGraph;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Edge, EdgeKind, Node, NodeKind, Provenance};

pub(super) const LOADER_EXTENSIONS: [&str; 4] = [".server.ts", ".server.js", ".ts", ".js"];

pub fn sveltekit_load_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let mut files = ctx.get_all_files();
    files.sort_unstable();
    files.dedup();
    let mut edges = Vec::new();
    for file in &files {
        let Some(stem) = route_file_stem(file) else {
            continue;
        };
        let Some(page) = ctx.get_nodes_in_file(file).into_iter().find(|n| n.kind == NodeKind::Component) else {
            continue;
        };
        for ext in LOADER_EXTENSIONS {
            let loader_file = format!("{stem}{ext}");
            if !ctx.is_indexed_file(&loader_file) {
                continue;
            }
            for hook in ctx.get_nodes_in_file(&loader_file).into_iter().filter(is_hook) {
                edges.push(Edge {
                    source: page.id.clone(),
                    target: hook.id,
                    kind: EdgeKind::Calls,
                    line: Some(page.start_line),
                    column: None,
                    provenance: Some(Provenance::Heuristic),
                    metadata: Some(serde_json::Map::from_iter([
                        ("synthesizedBy".into(), "sveltekit-load".into()),
                        ("via".into(), hook.name.into()),
                        ("registeredAt".into(), format!("{loader_file}:{}", hook.start_line).into()),
                    ])),
                });
            }
        }
    }
    edges
}

pub(super) fn route_file_stem(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".svelte")?;
    ["/+page", "/+layout"].iter().any(|tail| stem.ends_with(tail)).then_some(stem)
}

/// `load` or `actions` declared as a function, method, constant or variable, and every function or method: a
/// form action is its own node inside `actions` (callback-synthesizer.ts:3709-3710,3723-3728).
fn is_hook(node: &Node) -> bool {
    let named = matches!(node.kind, NodeKind::Function | NodeKind::Method | NodeKind::Constant | NodeKind::Variable)
        && matches!(node.name.as_str(), "load" | "actions");
    named || matches!(node.kind, NodeKind::Function | NodeKind::Method)
}
