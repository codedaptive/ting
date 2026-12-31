use std::io;
use std::path::Path;

use super::sibling_files::sibling_files;
use super::without_side_suffix::without_side_suffix;
use super::{search_index_file_path, search_tier_suffix};

pub(crate) fn remove_store_file_remnants(store_file: &Path) -> io::Result<()> {
    let search = search_index_file_path(store_file);
    let is_remnant = |path: &Path| {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return false;
        };
        let owner = without_side_suffix(name);
        if owner == name {
            return search_tier_suffix(&search, path).is_some();
        }
        let owner = path.with_file_name(owner);
        owner == store_file || search_tier_suffix(&search, &owner).is_some()
    };
    for path in sibling_files(store_file, is_remnant)? {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
        }
    }
    Ok(())
}
