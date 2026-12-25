use std::fs;
use std::io::{ErrorKind, Result};
use std::path::Path;

use ::store::location::rebuild_entry_of;

use super::foreign_store_names::foreign_store_names;

pub(crate) fn clear_rebuild_folder(folder: &Path, keep_foreign: bool) -> Result<bool> {
    let found = match fs::symlink_metadata(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(true),
        found => found?,
    };
    if !found.is_dir() {
        return Ok(false);
    }
    let foreign = if keep_foreign { foreign_store_names(folder)? } else { Default::default() };
    let mut emptied = true;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if rebuild_entry_of(&name) && !foreign.contains(&name) && (kind.is_file() || kind.is_symlink()) {
            absent_is_gone(fs::remove_file(entry.path()))?;
        } else {
            emptied = false;
        }
    }
    if emptied {
        absent_is_gone(fs::remove_dir(folder))?;
    }
    Ok(emptied)
}

fn absent_is_gone(removed: Result<()>) -> Result<()> {
    match removed {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
