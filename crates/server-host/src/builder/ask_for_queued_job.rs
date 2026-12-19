use super::ProjectBuilder;
use std::path::Path;

pub(crate) fn ask_for_queued_job(builder: &dyn ProjectBuilder, root: &Path, key: Option<&str>) {
    let _ = builder.queue_place_in(root, key, true);
}
