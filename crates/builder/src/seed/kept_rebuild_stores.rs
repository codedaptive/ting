use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ::store::location::{judge_store_file_content, ting_entry_of, TingEntry};

pub(crate) fn kept_rebuild_stores(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut kept = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if ting_entry_of(&entry.file_name()) != Some(TingEntry::Store) {
            continue;
        }
        let found = entry.metadata()?;
        if !found.is_file() || judge_store_file_content(&entry.path()).is_ting() {
            continue;
        }
        kept.push(entry.path());
    }
    kept.sort();
    Ok(kept)
}
