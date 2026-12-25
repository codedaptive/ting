use std::path::Path;

use store::location::{classify_db_file, DbFileKind};

use crate::folder::LiveHandle;

pub fn is_unfinished_index(db: &Path) -> bool {
    if matches!(db.try_exists(), Ok(false)) {
        return true;
    }
    if db.is_dir() {
        return false;
    }
    let _live = LiveHandle::open(db, "a seed schema check");
    matches!(classify_db_file(db), Ok(DbFileKind::NoFile | DbFileKind::NoStoreVersion))
}
