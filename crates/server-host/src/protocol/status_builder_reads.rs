use super::collect_builder_reads::collect_builder_reads;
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
    let by = deadline.at();
    let layer = {
        let builder = builder.clone();
        let root = root.clone();
        let key = key.clone();
        spawn_read(move || match by {
            Some(by) => builder.layer_state_by(&root, key.as_deref(), by),
            None => builder.layer_state_in(&root, key.as_deref(), false),
        })
    };
    let queue = spawn_read(move || match by {
        Some(by) => builder.queue_place_by(&root, key.as_deref(), by),
        None => builder.queue_place_in(&root, key.as_deref(), false),
    });
    collect_builder_reads(deadline, layer, queue)
}
