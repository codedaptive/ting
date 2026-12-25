use std::path::{Path, PathBuf};

use super::live_handle::live;
use ::shared::git::{canonical_path, resolve_path};

pub(crate) fn live_holders(database: &Path) -> Vec<&'static str> {
    let resolved = linked_database(database).unwrap_or_else(|| canonical_path(database));
    live()
        .iter()
        .filter(|entry| {
            entry.database == resolved || entry.database == database || entry.linked.as_deref() == Some(database)
        })
        .map(|entry| entry.holder)
        .collect()
}

fn linked_database(database: &Path) -> Option<PathBuf> {
    let folder = database.parent()?;
    let target = std::fs::read_link(folder).ok()?;
    Some(resolve_path(folder.parent()?, &target).join(database.file_name()?))
}
