use super::ProjectBuilder;
use ::server_core::protocol::QueuePlace;
use std::path::Path;

pub(crate) fn queued_place_of(builder: &dyn ProjectBuilder, root: &Path, key: Option<&str>) -> Option<u32> {
    match builder.queue_place_in(root, key) {
        Some(QueuePlace::Queued { jobs_ahead }) => Some(jobs_ahead),
        _ => None,
    }
}
