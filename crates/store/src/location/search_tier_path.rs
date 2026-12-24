use std::path::{Path, PathBuf};

use super::{search_base_path, search_delta_path};

pub fn search_tier_path(search_file: &Path, suffix: &str) -> Option<PathBuf> {
    match suffix {
        "" => Some(search_file.to_path_buf()),
        "-delta" => Some(search_delta_path(search_file)),
        _ => {
            let digits = suffix.strip_prefix("-base-")?;
            let generation = digits.parse::<i64>().ok()?;
            (generation >= 0 && digits == generation.to_string())
                .then(|| search_base_path(search_file, generation))
        }
    }
}
