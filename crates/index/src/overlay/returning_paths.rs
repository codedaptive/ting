use std::collections::BTreeSet;

use ::shared::FileRecord;
use ::source_files::SourceStat;
use ::store::StoreError;

pub(super) fn returning_paths(
    candidates: &BTreeSet<String>,
    layer: &mut dyn FnMut(&str) -> Result<Option<FileRecord>, StoreError>,
    base: &mut dyn FnMut(&str) -> Result<Option<String>, StoreError>,
    disk_matches: &dyn Fn(&str, &str, Option<(SourceStat, i64)>) -> bool,
) -> Result<Vec<String>, StoreError> {
    let mut returning = Vec::new();
    for path in candidates {
        let Some(record) = layer(path)? else { continue };
        let Some(hash) = base(path)? else { continue };
        let stat = SourceStat { size: record.size, modified_at: record.modified_at };
        if record.content_hash != hash && disk_matches(path, &record.content_hash, Some((stat, record.indexed_at))) {
            continue;
        }
        if disk_matches(path, &hash, None) {
            returning.push(path.clone());
        }
    }
    Ok(returning)
}
