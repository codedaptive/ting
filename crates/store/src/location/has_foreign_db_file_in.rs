use std::path::Path;

use super::database_path_in::database_path_in;
use super::is_foreign_db_file::is_foreign_db_file;

pub fn has_foreign_db_file_in(project_root: &Path, folder: Option<&str>) -> bool {
    is_foreign_db_file(&database_path_in(project_root, folder))
}
