use std::path::Path;

use super::remove_store_files::remove_store_files;
use crate::location::{preparing_graph_file_path, search_index_file_path};
use crate::StoreError;

pub(super) fn remove_preparing_files(state_dir: &Path, graph_id: i64) -> Result<(), StoreError> {
    let file = preparing_graph_file_path(state_dir, graph_id);
    remove_store_files(&file, &search_index_file_path(&file))
}
