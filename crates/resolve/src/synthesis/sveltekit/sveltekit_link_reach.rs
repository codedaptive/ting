use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use ::shared::{is_test_path, Language, NodeKind};

pub(crate) fn sveltekit_link_reach(
    graph: &dyn SynthesisGraph,
    _ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    if !held.paths.iter().any(|path| path.ends_with(".svelte") && !is_test_path(path)) {
        return LayerReach::default();
    }
    let mut nodes = graph.nodes_of_kind(NodeKind::Route);
    nodes.retain(|node| node.language == Language::Svelte && node.file_path.ends_with("/+page.svelte"));
    LayerReach { nodes, files: Vec::new() }
}
