use std::path::Path;

use super::BaseNeed;
use crate::folder::index_folder;
use crate::registry::ProjectKind;
use ::index::overlay::layer_has_finished_job;
use ::index::INDEXED_AT_COMMIT_KEY;
use ::store::location::database_path_in;
use ::store::Store;

pub(crate) fn base_unfinished((root, folder): &(String, Option<String>)) -> Option<BaseNeed> {
    let db = database_path_in(Path::new(root), index_folder(folder.as_deref()).as_deref());
    if !layer_has_finished_job(&db, None) {
        return Some(BaseNeed::Build(ProjectKind::Index));
    }
    match Store::open_reader(&db).and_then(|store| store.metadata(INDEXED_AT_COMMIT_KEY)) {
        Ok(Some(commit)) if !commit.is_empty() => None,
        _ => Some(BaseNeed::Revision),
    }
}
