use std::path::Path;

use super::hold_key::HoldKey;
use super::index_needs_rebuild::index_needs_rebuild;
use super::queued_place_of::queued_place_of;
use super::service_shared::ServiceShared;
use super::QueuePlace;
use crate::folder::index_folder;
use ::store::location::database_path_in;

pub(super) fn queue_place_of(shared: &ServiceShared, root: &str, folder: Option<&str>) -> QueuePlace {
    let key = HoldKey::of(Path::new(root), folder);
    if let Some(place) = queued_place_of(shared, &key) {
        return place;
    }
    let db = database_path_in(Path::new(&key.root), index_folder(key.folder.as_deref()).as_deref());
    if index_needs_rebuild(&db) { QueuePlace::OlderFormat } else { QueuePlace::NotQueued }
}
