use crate::engine::Engine;
use ::server_core::projects::folder_key;
use ::server_core::protocol::{QueuePlace, QueuedPlace};
use std::path::Path;

pub(super) fn building_queue_place(engine: &Engine, root: &Path, folder: Option<&str>) -> Option<QueuedPlace> {
    let key = folder_key(root, folder);
    match engine.builder.as_deref().and_then(|builder| builder.queue_place_in(root, key.as_deref())) {
        Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }) => {
            Some(QueuedPlace { jobs_ahead, cold_builds_ahead })
        }
        _ => None,
    }
}
