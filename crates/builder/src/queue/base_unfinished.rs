use std::path::Path;

use crate::folder::{index_folder, is_old_format};
use ::store::location::database_path_in;
use ::store::Store;

pub(crate) fn base_unfinished((root, folder): &(String, Option<String>)) -> bool {
    let db = database_path_in(Path::new(root), index_folder(folder.as_deref()).as_deref());
    !db.is_file() || is_old_format(&db)
        || !Store::open_reader(&db).and_then(|store| store.write_count()).is_ok_and(|n| n > 0)
}
