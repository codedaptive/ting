use std::collections::HashMap;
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
    held: &dyn Fn(&str) -> bool,
) -> Result<PendingChangeCounts, StoreError> {
    let records: HashMap<&str, &FileRecord> = records.iter().map(|file| (file.path.as_str(), file)).collect();
    let mut counts = PendingChangeCounts::default();
    for path in candidates {
        if !held(&path) {
            continue;
        }
        let record = records.get(path.as_str()).copied();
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
