use std::path::Path;

use super::search_tier_path;

pub fn search_tier_suffix(search_file: &Path, candidate: &Path) -> Option<String> {
    let stem = search_file.file_stem()?.to_str()?;
    let suffix = candidate.file_stem()?.to_str()?.strip_prefix(stem)?;
    (search_tier_path(search_file, suffix)? == candidate).then(|| suffix.to_owned())
}
