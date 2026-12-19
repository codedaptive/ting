use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::classify_discovered_path::classify_discovered_path;
use super::PendingChangeCounts;
use ::shared::FileRecord;
use ::source_files::SourceStat;
use ::store::StoreError;

pub(super) fn count_candidate_changes(
    root: &Path,
    candidates: impl IntoIterator<Item = String>,
    records: &[FileRecord],
    discovered: &dyn Fn(&str, bool) -> bool,
    left_out: &dyn Fn() -> HashSet<String>,
) -> Result<PendingChangeCounts, StoreError> {
    let records: HashMap<&str, &FileRecord> = records.iter().map(|file| (file.path.as_str(), file)).collect();
    let left_out = LazyCell::new(left_out);
    let mut counts = PendingChangeCounts::default();
    for path in candidates {
        let record = records.get(path.as_str()).copied();
        if root.join(&path).symlink_metadata().is_err() && left_out.contains(&path) {
            continue;
        }
        counts.include(classify_discovered_path(
            root,
            &path,
            record.map(|file| file.content_hash.as_str()),
            record.map(|file| {
                (
                    SourceStat {
                        size: file.size,
                        modified_at: file.modified_at,
                    },
                    file.indexed_at,
                )
            }),
            discovered(&path, record.is_some()),
        ));
    }
    Ok(counts)
}
