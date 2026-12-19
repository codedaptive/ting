use crate::builder::queued_place_of;
use crate::engine::Engine;
use ::server_core::projects::folder_key;
use ::server_core::protocol::QueuedPlace;
use std::path::Path;

pub(super) fn building_queue_place(engine: &Engine, root: &Path, folder: Option<&str>) -> Option<QueuedPlace> {
    queued_place_of(engine.builder.as_deref()?, root, folder_key(root, folder).as_deref())
}
