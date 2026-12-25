use std::path::{Path, PathBuf};

use crate::location::{search_index_file_path, search_tier_path, search_tier_suffix};
use crate::StoreError;

pub(super) fn file_targets(files: &[PathBuf], dest: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let Some((store, tiers)) = files.split_first() else {
        return Ok(Vec::new());
    };
    let source = search_index_file_path(store);
    let search = search_index_file_path(dest);
    let mut targets = vec![dest.to_path_buf()];
    for tier in tiers {
        targets.push(
            search_tier_suffix(&source, tier)
                .and_then(|suffix| search_tier_path(&search, &suffix))
                .ok_or_else(|| StoreError::Unreadable {
                    path: tier.clone(),
                    reason: format!("not a search index file of {}", source.display()),
                })?,
        );
    }
    Ok(targets)
}
