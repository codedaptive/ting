use std::path::Path;

use crate::database::admitted_version;
use crate::schema::STORE_KIT_ID;

impl crate::Store {
    pub fn recorded_format(path: &Path) -> Option<i32> {
        match admitted_version(path, STORE_KIT_ID, 0.0) {
            Ok(Some((_, version))) if version != 0 => Some(version),
            _ => None,
        }
    }
}
