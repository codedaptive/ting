use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;

use ::store::location::{classify_db_file, sidecar_path, ting_entry_of, DbFileKind, TingEntry, SQLITE_SIDE_SUFFIXES};

pub(super) fn foreign_store_names(folder: &Path) -> io::Result<HashSet<OsString>> {
    let mut names = HashSet::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        if ting_entry_of(&name) != Some(TingEntry::Store) {
            continue;
        }
        let found = entry.metadata()?;
        if !found.is_file() || found.len() == 0 {
            continue;
        }
        if !matches!(classify_db_file(&entry.path()), Ok(DbFileKind::NoStoreVersion | DbFileKind::StoreVersion(_))) {
            names.extend(SQLITE_SIDE_SUFFIXES.iter().map(|side| sidecar_path(Path::new(&name), side).into_os_string()));
            names.insert(name);
        }
    }
    Ok(names)
}
