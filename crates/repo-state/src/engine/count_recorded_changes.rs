use std::collections::HashSet;
use std::path::Path;

use super::count_candidate_changes::count_candidate_changes;
use super::is_scope_file::is_scope_file;
use super::PendingChangeCounts;
use ::shared::FileRecord;
use ::store::StoreError;

pub fn count_recorded_changes(
    root: &Path,
    pending: &[String],
    records_of: &mut dyn FnMut(&[&str]) -> Result<Vec<FileRecord>, StoreError>,
    in_scope: &dyn Fn(&str) -> bool,
    left_out: &dyn Fn() -> HashSet<String>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let mut candidates = pending.to_vec();
    candidates.sort_unstable();
    candidates.dedup();
    if candidates.iter().any(|path| {
        is_scope_file(path)
            || path.ends_with('/')
            || root.join(path).symlink_metadata().is_ok_and(|m| m.is_dir())
    }) {
        return Ok(None);
    }
    let records = records_of(&candidates.iter().map(String::as_str).collect::<Vec<_>>())?;
    count_candidate_changes(
        root,
        candidates,
        &records,
        &|path, has_record| {
            has_record || (root.join(path).symlink_metadata().is_ok() && in_scope(path))
        },
        left_out,
    )
    .map(Some)
}
