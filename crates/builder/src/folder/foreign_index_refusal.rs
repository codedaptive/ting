use std::path::Path;

use store::location::{database_path_in, has_foreign_db_file_in};

pub(crate) fn foreign_index_refusal(root: &Path, data_folder: Option<&str>, operation: &str) -> Option<String> {
    has_foreign_db_file_in(root, data_folder).then(|| {
        format!(
            "{} is not a Ting index; {operation} left it untouched",
            database_path_in(root, data_folder).display()
        )
    })
}
