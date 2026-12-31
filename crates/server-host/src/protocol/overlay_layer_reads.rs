use super::queued_layer_state::queued_layer_state;
use super::session_cli_command::BuilderReads;
use crate::engine::Engine;
use ::server_core::protocol::LayerState;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub(super) enum OverlayLayer {
    Unknown,
    Updating,
    Built,
    Unbuilt { building: bool },
}

pub(super) fn overlay_layer_reads(
    engine: &Engine,
    root: &Path,
    key: Option<&str>,
    reads: BuilderReads,
) -> (OverlayLayer, BuilderReads) {
    if reads.0.is_some() {
        return (OverlayLayer::Unknown, reads);
    }
    let (_, place, mut late) = reads;
    match engine.own_layer_built(root, key) {
        None => (OverlayLayer::Unknown, (None, place, late)),
        Some(_) if matches!(place, Some(::server_core::protocol::QueuePlace::Running)) => {
            late.retain(|part| *part != "layerBuild");
            (OverlayLayer::Updating, (None, place, late))
        }
        Some(true) => {
            late.retain(|part| *part != "layerBuild");
            (OverlayLayer::Built, (Some(LayerState::Built), place, late))
        }
        Some(false) => {
            let layer = queued_layer_state(place.as_ref());
            if layer.is_some() {
                late.retain(|part| *part != "layerBuild");
            }
            let building = layer.is_none() && late.is_empty();
            (OverlayLayer::Unbuilt { building }, (layer, place, late))
        }
    }
}
