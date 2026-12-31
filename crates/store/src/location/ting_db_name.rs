use std::path::Path;

use super::store_file_for::store_file_for;
use super::{search_index_file_path, search_tier_suffix};

pub(super) fn ting_db_name(name: &str) -> bool {
    let store_file = store_file_for(name);
    Path::new(name) == store_file
        || search_tier_suffix(&search_index_file_path(&store_file), Path::new(name)).is_some()
}
