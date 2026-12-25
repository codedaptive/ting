use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::path::Path;

use ::store::location::{sidecar_path, SQLITE_SIDE_SUFFIXES};

use super::kept_rebuild_stores::kept_rebuild_stores;

pub(super) fn kept_rebuild_store_names(folder: &Path) -> io::Result<HashSet<OsString>> {
    let mut names = HashSet::new();
    for path in kept_rebuild_stores(folder)? {
        let Some(name) = path.file_name() else { continue };
        names.extend(SQLITE_SIDE_SUFFIXES.iter().map(|side| sidecar_path(Path::new(name), side).into_os_string()));
        names.insert(name.to_os_string());
    }
    Ok(names)
}
