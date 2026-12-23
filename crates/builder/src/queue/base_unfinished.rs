use std::path::Path;

use crate::folder::index_folder;
use ::index::overlay::layer_has_finished_job;
use ::store::location::database_path_in;

pub(crate) fn base_unfinished((root, folder): &(String, Option<String>)) -> bool {
    let db = database_path_in(Path::new(root), index_folder(folder.as_deref()).as_deref());
    !layer_has_finished_job(&db, None)
}
