use crate::folder::{index_folder, is_rebuild_in_progress_in, lock_path_in};
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path_in;
use ::store::{IndexCompletion, Store};
use std::path::Path;

pub(super) fn base_index_ready(base: &Path, folder: Option<&str>) -> bool {
    let db = database_path_in(base, index_folder(folder).as_deref());
    !Store::needs_rebuild(&db)
        && !is_rebuild_in_progress_in(base, folder)
        && !lock_path_in(base, folder, REBUILD_LOCK_FILE).exists()
        && matches!(
            Store::open_reader(&db).and_then(|s| s.own_completion()),
            Ok(IndexCompletion::Complete)
        )
}
