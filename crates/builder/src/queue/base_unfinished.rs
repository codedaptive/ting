use std::path::Path;

use crate::folder::{index_folder, LiveHandle};
use ::store::location::database_path_in;
use ::store::Store;

pub(crate) fn base_unfinished((root, folder): &(String, Option<String>)) -> bool {
    let db = database_path_in(Path::new(root), index_folder(folder.as_deref()).as_deref());
    let _live = LiveHandle::open(&db, "a base finish check");
    !db.is_file()
        || Store::needs_rebuild(&db)
        || !Store::open_reader(&db).and_then(|store| store.write_count()).is_ok_and(|n| n > 0)
}
