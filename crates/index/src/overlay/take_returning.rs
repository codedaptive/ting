use std::collections::BTreeSet;

use super::returning_paths::returning_paths;
use ::shared::FileRecord;
use ::source_files::SourceStat;
use ::store::StoreError;
use ::watcher::ChangeSet;

pub(super) fn take_returning(
    changes: &mut ChangeSet,
    candidates: &BTreeSet<String>,
    layer: &mut dyn FnMut(&str) -> Result<Option<FileRecord>, StoreError>,
    base: &mut dyn FnMut(&str) -> Result<Option<String>, StoreError>,
    disk_matches: &dyn Fn(&str, &str, Option<(SourceStat, i64)>) -> bool,
) -> Result<Vec<String>, StoreError> {
    let returning = returning_paths(candidates, layer, base, disk_matches)?;
    if !returning.is_empty() {
        let keep = |p: &String| returning.binary_search(p).is_err();
        changes.added.retain(keep);
        changes.changed.retain(keep);
        changes.removed.retain(keep);
    }
    Ok(returning)
}
