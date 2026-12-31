use std::collections::BTreeSet;
use std::path::Path;

use super::count_candidate_changes::count_candidate_changes;
use super::is_scope_file::is_scope_file;
use super::still_a_recorded_source::still_a_recorded_source;
use super::{root_prefix, vcs_changes_since, PendingChangeCounts, PlainScope};
use crate::Vcs;
use ::shared::FileRecord;
use ::store::StoreError;

pub fn count_plain_changes(
    root: &Path,
    vcs: &dyn Vcs,
    plain: &PlainScope,
    records_of: &mut dyn FnMut(&[&str]) -> Result<Vec<FileRecord>, StoreError>,
    in_scope: &dyn Fn(&str) -> bool,
    held: &dyn Fn(&str) -> bool,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let Some((top, prefix)) = root_prefix(vcs, root) else {
        return Ok(None);
    };
    let on_disk = |path: &str| root.join(path).symlink_metadata().is_ok();
    let on_disk_from_top = |path: &str| top.join(path).symlink_metadata().is_ok();
    let Ok(changes) = vcs_changes_since(vcs, &top, &plain.recorded, &on_disk_from_top) else {
        return Ok(None);
    };
    let under_root = |path: String| path.strip_prefix(prefix.as_str()).map(str::to_owned);
    let targets: BTreeSet<String> = changes.targets.into_iter().filter_map(under_root).collect();
    let settled = plain
        .previous
        .iter()
        .any(|path| !targets.contains(path) && on_disk(path));
    let mut candidates = targets;
    candidates.extend(changes.links.into_iter().filter_map(under_root));
    candidates.extend(plain.previous.iter().cloned());
    if candidates.iter().any(|path| {
        path.ends_with('/')
            || (settled && is_scope_file(path))
            || root
                .join(path)
                .symlink_metadata()
                .is_ok_and(|meta| meta.is_dir())
    }) {
        return Ok(None);
    }
    let candidates: Vec<String> = candidates.into_iter().collect();
    let records = records_of(&candidates.iter().map(String::as_str).collect::<Vec<_>>())?;
    count_candidate_changes(
        root,
        candidates,
        &records,
        &|path, has_record| {
            still_a_recorded_source(root, path, has_record) || (on_disk(path) && in_scope(path))
        },
        held,
    )
    .map(Some)
}
