use std::fs;
use std::path::{Path, PathBuf};

use crate::seed::store_files_in;
use ::store::location::{is_ting_store_file, REBUILD_FOLDER};

pub(super) fn non_ting_store_beside(index_dir: &Path) -> Option<PathBuf> {
    let scratch = index_dir.join(REBUILD_FOLDER);
    let scratch_is_folder = fs::symlink_metadata(&scratch).is_ok_and(|found| found.is_dir());
    let folders = std::iter::once(index_dir.to_path_buf()).chain(scratch_is_folder.then_some(scratch));
    folders
        .flat_map(|folder| store_files_in(&folder).unwrap_or_default())
        .find(|path| !is_ting_store_file(path))
}
