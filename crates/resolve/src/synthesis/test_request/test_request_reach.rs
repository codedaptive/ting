use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use super::is_test_request_file;
use ::shared::NodeKind;

pub(crate) fn test_request_reach(
    graph: &dyn SynthesisGraph,
    _ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    if !held.paths.iter().any(|path| is_test_request_file(path)) {
        return LayerReach::default();
    }
    LayerReach {
        nodes: graph.nodes_of_kind(NodeKind::Route),
        ..LayerReach::default()
    }
}
