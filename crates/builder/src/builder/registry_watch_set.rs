use std::collections::BTreeSet;

use ::watcher::LineageWatch;

#[derive(Default)]
pub(super) struct RegistryWatchSet {
    pub(super) folders: BTreeSet<String>,
    pub(super) watches: Vec<LineageWatch>,
    pub(super) stale: bool,
}
