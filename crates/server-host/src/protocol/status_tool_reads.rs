use super::overlay_layer_reads::overlay_layer_reads;
use super::status_builder_reads::status_builder_reads;
use server_core::deadline::SystemClock;
use crate::engine::Engine;
use server_core::anchor::FencedSelection;
use server_core::deadline::Deadline;
use server_core::projects::folder_key;
use server_core::protocol::StatusReads;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(super) fn status_tool_reads(
    engine: &Engine,
    project_path: &Path,
    received: Instant,
    bound: Duration,
    select: &dyn Fn(&Path, &dyn Fn(&Path) -> bool) -> FencedSelection,
) -> StatusReads {
    let deadline = Deadline::since(Arc::new(SystemClock), received, bound);
    let root = match select(project_path, &|dir: &Path| engine.projects.is_fenced_in(dir, None)) {
        FencedSelection::Fenced(dir) => {
            return StatusReads {
                deadline,
                layer_state: None,
                queue_place: None,
                not_read_in_time: Vec::new(),
                rebuilding_or_removing: true,
                index_root: dir,
            };
        }
        FencedSelection::Selected(root) => root.unwrap_or_else(|| project_path.to_path_buf()),
    };
    let key = folder_key(&root, None);
    let (_, (layer_state, queue_place, not_read_in_time)) = overlay_layer_reads(
        engine,
        &root,
        key.as_deref(),
        status_builder_reads(engine.builder.clone(), &root, key.as_deref(), &deadline),
    );
    StatusReads { deadline, layer_state, queue_place, not_read_in_time, rebuilding_or_removing: false, index_root: root }
}
