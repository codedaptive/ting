use std::path::Path;

use super::{search_base_path, search_delta_path};

pub fn search_tier_suffix(search_file: &Path, candidate: &Path) -> Option<String> {
    if candidate == search_file {
        return Some(String::new());
    }
    if candidate == search_delta_path(search_file) {
        return Some("-delta".into());
    }
    let (_, digits) = candidate.file_stem()?.to_str()?.rsplit_once("-base-")?;
    let generation = digits.parse::<i64>().ok().filter(|generation| *generation >= 0)?;
    (candidate == search_base_path(search_file, generation)).then(|| format!("-base-{generation}"))
}
