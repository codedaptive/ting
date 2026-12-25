use std::fs::{self, File};
use std::path::{Path, PathBuf};

use ::store::location::{ting_entry_of, TingEntry, REBUILD_FOLDER};

pub(crate) fn unreadable_store_in(folder: &Path) -> Option<PathBuf> {
    let scratch = folder.join(REBUILD_FOLDER);
    unreadable_store_directly_in(folder).or_else(|| {
        fs::symlink_metadata(&scratch)
            .is_ok_and(|found| found.is_dir())
            .then(|| unreadable_store_directly_in(&scratch))
            .flatten()
    })
}

fn unreadable_store_directly_in(folder: &Path) -> Option<PathBuf> {
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|entry| ting_entry_of(&entry.file_name()) == Some(TingEntry::Store))
        .map(|entry| entry.path())
        .find(|path| {
            fs::symlink_metadata(path).is_ok_and(|found| found.is_file() && found.len() > 0) && File::open(path).is_err()
        })
}
