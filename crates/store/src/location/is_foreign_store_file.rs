use std::path::Path;

use super::is_foreign_store_file_with_key::is_foreign_store_file_with_key;
use super::INSTALL_KEY_FILE;

pub fn is_foreign_store_file(db_path: &Path) -> bool {
    is_foreign_store_file_with_key(db_path, &db_path.with_file_name(INSTALL_KEY_FILE))
}
