use super::cli_root::CliRoot;
use crate::builder::ProjectBuilder;
use ::server_core::protocol::QueuePlace;
use std::path::PathBuf;

pub(super) fn unfinished_index_root(builder: &dyn ProjectBuilder, root: PathBuf, key: Option<&str>) -> CliRoot {
    if let Some(QueuePlace::Queued { .. } | QueuePlace::Running) = builder.queue_place_in(&root, key, true) {
        return CliRoot::Building(root);
    }
    CliRoot::from_ensure(builder.ensure_in(&root, &root, key), CliRoot::Ready(root))
}
