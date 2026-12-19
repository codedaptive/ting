use server_core::deadline::Deadline;
use server_core::protocol::{LayerState, QueuePlace};
use std::sync::mpsc::Receiver;

pub(super) fn collect_builder_reads(
    deadline: &Deadline,
    layer: Receiver<Option<LayerState>>,
    queue: Receiver<Option<QueuePlace>>,
) -> (Option<LayerState>, Option<QueuePlace>, Vec<&'static str>) {
    let mut missing = Vec::new();
    let layer = deadline.wait_for(&layer).unwrap_or_else(|| {
        missing.push("layerBuild");
        None
    });
    let queue = deadline.wait_for(&queue).unwrap_or_else(|| {
        missing.push("indexSync");
        None
    });
    (layer, queue, missing)
}
