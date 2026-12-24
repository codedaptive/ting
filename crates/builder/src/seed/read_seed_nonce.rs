use std::path::Path;

use store::location::{classify_db_file, database_path_in, DbFileKind};
use store::Store;

use super::SEED_NONCE_KEY;
use crate::folder::{index_folder, LiveHandle};

pub fn read_seed_nonce(root: &Path, folder: Option<&str>) -> Option<String> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    let _live = LiveHandle::open(&db, "a seed nonce read");
    let Ok(DbFileKind::StoreVersion(_)) = classify_db_file(&db) else {
        return None;
    };
    let reader = Store::open_reader(&db).ok()?;
    reader.metadata(SEED_NONCE_KEY).ok().flatten().filter(|nonce| !nonce.is_empty())
}
