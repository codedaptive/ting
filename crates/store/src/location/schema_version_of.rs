use std::path::Path;

use super::{classify_db_file, DbFileKind};

impl crate::Store {
    pub fn schema_version_of(path: &Path) -> Option<i32> {
        match classify_db_file(path) {
            Ok(DbFileKind::StoreVersion(version)) => Some(version),
            _ => None,
        }
    }
}
