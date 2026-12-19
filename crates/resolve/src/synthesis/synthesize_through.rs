use std::collections::HashSet;

use super::go_implements::go_implements_edges;
use super::go_method_contains::go_method_contains_edges;
use super::{keeps_mock_edge, StagedSynthesisGraph, SynthPass, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use ::shared::{Edge, Language};

static PREREQUISITES: [SynthPass; 2] = [
    SynthPass {
        name: "goMethodContains",
        gate: |languages| languages.contains(&Language::Go),
        run: go_method_contains_edges,
    },
    SynthPass {
        name: "goImplements",
        gate: |languages| languages.contains(&Language::Go),
        run: go_implements_edges,
    },
];

pub(crate) fn synthesize_through(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    passes: &[SynthPass],
    run: &dyn Fn(&SynthPass, &dyn SynthesisGraph, &dyn ResolutionContext) -> Vec<Edge>,
) -> Vec<Edge> {
    let languages = graph.file_languages();
    let mut view = StagedSynthesisGraph { inner: graph, staged: Vec::new() };
    for pass in PREREQUISITES.iter().filter(|pass| (pass.gate)(&languages)) {
        let edges = run(pass, &view, ctx);
        view.staged.extend(edges);
    }
    let pass_edges: Vec<Vec<Edge>> = passes
        .iter()
        .filter(|pass| (pass.gate)(&languages))
        .map(|pass| run(pass, &view, ctx))
        .collect();
    let mut seen = HashSet::new();
    let merged = pass_edges
        .into_iter()
        .flatten()
        .filter(|edge| seen.insert(format!("{}>{}", edge.source, edge.target)))
        .filter(|edge| keeps_mock_edge(ctx, edge));
    view.staged.into_iter().chain(merged).collect()
}
