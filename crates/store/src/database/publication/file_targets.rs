use std::path::{Path, PathBuf};

use crate::location::{
    search_base_path, search_delta_path, search_index_file_path, search_tier_suffix,
};

pub(super) fn file_targets(files: &[PathBuf], dest: &Path) -> Vec<PathBuf> {
    let Some((store, tiers)) = files.split_first() else {
        return Vec::new();
    };
    let source = search_index_file_path(store);
    let search = search_index_file_path(dest);
    let mut targets = vec![dest.to_path_buf()];
    for tier in tiers {
        let suffix = search_tier_suffix(&source, tier).unwrap_or_default();
        targets.push(match suffix.strip_prefix("-base-").map(str::parse::<i64>) {
            Some(Ok(generation)) => search_base_path(&search, generation),
            _ if suffix == "-delta" => search_delta_path(&search),
            _ => search.clone(),
        });
    }
    targets
}
