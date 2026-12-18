use crate::builder::ProjectBuilder;
use server_core::deadline::{spawn_read, Deadline};
use server_core::protocol::{LayerState, QueuePlace};
use std::path::Path;
use std::sync::Arc;

pub(super) fn status_builder_reads(
    builder: Option<Arc<dyn ProjectBuilder>>,
    root: &Path,
    key: Option<&str>,
    deadline: &Deadline,
) -> (Option<LayerState>, Option<QueuePlace>, Vec<&'static str>) {
    let Some(builder) = builder else {
        return (None, None, Vec::new());
    };
    let root = root.to_path_buf();
    let key = key.map(str::to_owned);
    let layer = {
        let builder = builder.clone();
        let root = root.clone();
        let key = key.clone();
        spawn_read(move || builder.layer_state_in(&root, key.as_deref()))
    };
    let queue = spawn_read(move || builder.queue_place_in(&root, key.as_deref()));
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
