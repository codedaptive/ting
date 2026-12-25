use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ::store::location::{ting_entry_of, TingEntry};

pub(crate) fn store_files_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if ting_entry_of(&entry.file_name()) != Some(TingEntry::Store) {
            continue;
        }
        let found = entry.metadata()?;
        if found.is_file() && found.len() > 0 {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}
