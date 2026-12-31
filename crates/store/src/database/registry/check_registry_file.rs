use std::fs::Metadata;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::registry_metadata::registry_metadata;
use crate::StoreError;

pub(super) fn check_registry_file(path: &Path, opened: &Metadata) -> Result<(), StoreError> {
    let replaced = || StoreError::RegistryReplaced { path: path.to_owned() };
    let current = match registry_metadata(path) {
        Err(StoreError::NoIndex { .. }) => return Err(replaced()),
        result => result?,
    };
    #[cfg(unix)]
    let same = (opened.dev(), opened.ino()) == (current.dev(), current.ino());
    #[cfg(not(unix))]
    let same = match (opened.created(), current.created()) {
        (Ok(before), Ok(now)) => before == now,
        _ => true,
    };
    if same && current.is_file() {
        return Ok(());
    }
    Err(replaced())
}
