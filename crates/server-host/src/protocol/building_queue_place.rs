use crate::builder::queued_place_of;
use crate::engine::Engine;
use ::server_core::projects::folder_key;
use std::path::Path;

pub(super) fn building_queue_place(engine: &Engine, root: &Path, folder: Option<&str>) -> Option<u32> {
    queued_place_of(engine.builder.as_deref()?, root, folder_key(root, folder).as_deref())
}
