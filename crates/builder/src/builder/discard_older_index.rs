use std::path::Path;

use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use ::index::discard_project_index;
use ::store::location::database_path_in;
use ::store::Store;

pub(super) fn discard_older_index(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
    let db = database_path_in(root, index_folder(folder).as_deref());
    if !Store::needs_rebuild(&db) {
        return;
    }
    match discard_project_index(&db) {
        Ok(None) => {}
        Ok(Some(warning)) => shared.log(&format!("{}: {warning}", root.display())),
        Err(error) => shared.log(&format!("could not discard {}: {error}", db.display())),
    }
}
