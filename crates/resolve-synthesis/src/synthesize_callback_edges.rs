//! Gated, first-edge-wins synthesis merge (fork 4fdda779, callback-synthesizer.ts:5471-5719).

use std::collections::HashSet;

use resolve_go_implements::go_implements_edges;
use resolve_go_method_contains::go_method_contains_edges;
use resolve_synthesis_graph::{StagedSynthesisGraph, SynthPass, SynthesisGraph, is_manual_mock_path};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_files::is_test_path;
use ::shared_model::{Edge, Language};

/// The fork's Go pre-passes, run in order before SYNTH_PASSES (4fdda779 callback-synthesizer.ts:5345-5351,
/// :5545-5574): goMethodContains, then goImplements, which reads the `contains` edges the first row staged.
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

/// Run the synthesis over a staged view of `graph` (4fdda779 db/synthesis-stage.ts:30-41): stored synthesized edges
/// are hidden, so a rerun sees what a cold build sees. The gated prerequisite rows run first, each row's edges staged
/// into the view before the next row and before `passes` read it (callback-synthesizer.ts:5545-5563); then the gated
/// `passes` run on the view in slice order. The first edge per source>target wins and production-to-mock edges are
/// dropped, over the passes' output only (:5692-5708). Returns the prerequisite edges first, then the merged edges,
/// as the fork's count covers both (:5719).
pub fn synthesize_callback_edges(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    passes: &[SynthPass],
) -> Vec<Edge> {
    let languages = graph.file_languages();
    let mut view = StagedSynthesisGraph { inner: graph, staged: Vec::new() };
    for pass in PREREQUISITES.iter().filter(|pass| (pass.gate)(&languages)) {
        let edges = (pass.run)(&view, ctx);
        view.staged.extend(edges);
    }
    let pass_edges: Vec<Vec<Edge>> = passes
        .iter()
        .filter(|pass| (pass.gate)(&languages))
        .map(|pass| (pass.run)(&view, ctx))
        .collect();
    let mock_nodes: HashSet<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|file| is_manual_mock_path(file))
        .flat_map(|file| ctx.get_nodes_in_file(&file))
        .map(|node| node.id)
        .collect();
    let mut seen = HashSet::new();
    let merged = pass_edges
        .into_iter()
        .flatten()
        .filter(|edge| seen.insert(format!("{}>{}", edge.source, edge.target)))
        .filter(|edge| {
            !mock_nodes.contains(&edge.target)
                || ctx
                    .get_node_by_id(&edge.source)
                    .is_none_or(|source| is_test_path(&source.file_path))
        });
    view.staged.into_iter().chain(merged).collect()
}
