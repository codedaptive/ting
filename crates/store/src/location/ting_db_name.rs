use std::path::Path;

use super::{search_tier_suffix, DATABASE_FILENAME, SEARCH_INDEX_FILENAME};

pub(super) fn ting_db_name(name: &str) -> bool {
    name == DATABASE_FILENAME
        || search_tier_suffix(Path::new(SEARCH_INDEX_FILENAME), Path::new(name)).is_some()
}
