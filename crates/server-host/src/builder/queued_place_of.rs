use super::ProjectBuilder;
use ::server_core::protocol::{QueuePlace, QueuedPlace};
use std::path::Path;

pub(crate) fn queued_place_of(builder: &dyn ProjectBuilder, root: &Path, key: Option<&str>) -> Option<QueuedPlace> {
    match builder.queue_place_in(root, key, true) {
        Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }) => Some(QueuedPlace { jobs_ahead, cold_builds_ahead }),
        _ => None,
    }
}
