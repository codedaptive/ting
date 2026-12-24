use std::path::Path;

use host_lock::writer::REBUILD_LOCK_FILE;
use store::location::{classify_db_file, database_path_in, is_initialized_in, DbFileKind};
use store::schema::STORE_SCHEMA_VERSION;
use store::{IndexCompletion, Store};

use crate::folder::{index_folder, lock_path_in, LiveHandle};

pub fn is_finished_index(root: &Path, folder: Option<&str>) -> bool {
    let data_folder = index_folder(folder);
    let db = database_path_in(root, data_folder.as_deref());
    let _live = LiveHandle::open(&db, "a seed finish check");
    db.is_file()
        && is_initialized_in(root, data_folder.as_deref())
        && !lock_path_in(root, folder, REBUILD_LOCK_FILE).exists()
        && matches!(classify_db_file(&db), Ok(DbFileKind::StoreVersion(v)) if v == STORE_SCHEMA_VERSION)
        && matches!(
            Store::open_reader(&db).and_then(|store| store.own_completion()),
            Ok(IndexCompletion::Complete)
        )
}
