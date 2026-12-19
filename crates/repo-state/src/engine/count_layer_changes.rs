use std::collections::HashSet;
use std::path::Path;

use super::count_candidate_changes::count_candidate_changes;
use super::is_scope_file::is_scope_file;
use super::{vcs_changes_since, LayerScope, PendingChangeCounts};
use crate::Vcs;
use ::shared::FileRecord;
use ::store::StoreError;

pub(crate) fn count_layer_changes(
    root: &Path,
    vcs: &dyn Vcs,
    layer: &LayerScope,
    records_of: &mut dyn FnMut(&[&str]) -> Result<Vec<FileRecord>, StoreError>,
    in_scope: &dyn Fn(&str) -> bool,
    left_out: &dyn Fn() -> HashSet<String>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let on_disk = |path: &str| root.join(path).symlink_metadata().is_ok();
    let Ok(changes) = vcs_changes_since(vcs, root, &layer.recorded, &on_disk) else {
        return Ok(None);
    };
    let mut candidates = changes.targets;
    candidates.extend(changes.links);
    candidates.extend(layer.previous.iter().cloned());
    candidates.extend(layer.held.iter().cloned());
    let scope_moved = candidates.iter().any(|path| is_scope_file(path));
    let candidates: Vec<_> = candidates.into_iter().collect();
    let records = records_of(&candidates.iter().map(String::as_str).collect::<Vec<_>>())?;
    count_candidate_changes(
        root,
        candidates,
        &records,
        &|path, has_record| (has_record && !scope_moved) || in_scope(path),
        left_out,
    )
    .map(Some)
}
