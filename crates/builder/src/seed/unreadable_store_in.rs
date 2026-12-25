use std::fs::{self, File};
use std::path::{Path, PathBuf};

use ::store::location::REBUILD_FOLDER;

use super::store_files_in::store_files_in;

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
    store_files_in(folder).ok()?.into_iter().find(|path| File::open(path).is_err())
}
