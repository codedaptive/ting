use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::path::Path;

use ::store::location::{sidecar_path, SQLITE_SIDE_SUFFIXES};

use super::shown_ting_store::shown_ting_store;
use super::store_files_in::store_files_in;

pub(super) fn foreign_store_names(folder: &Path) -> io::Result<HashSet<OsString>> {
    let mut names = HashSet::new();
    for path in store_files_in(folder)? {
        if shown_ting_store(&path) || std::fs::metadata(&path).is_ok_and(|found| found.len() == 0) {
            continue;
        }
        let Some(name) = path.file_name() else { continue };
        names.extend(SQLITE_SIDE_SUFFIXES.iter().map(|side| sidecar_path(Path::new(name), side).into_os_string()));
        names.insert(name.to_os_string());
    }
    Ok(names)
}
