use std::path::Path;

use super::{
    layer_path, record_lock_wait::LOCK_WAIT, registered_project_of, settle_project_if_unchanged,
    store_layer::store_layer, with_record_lock, GoneTeardown, RecordSettlement, SettleOutcome,
};
use crate::folder::is_absent;
use shared::git::canonical_path;

pub fn tear_down_gone_root(
    state_dir: &Path,
    root: &Path,
    release: &dyn Fn(&str) -> Result<(), String>,
) -> Result<GoneTeardown, String> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    let failure = |e: std::io::Error| format!("could not tear down {}: {e}", root.display());
    let snapshot = with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        if !is_absent(root) {
            return Ok(None);
        }
        Ok(Some((registered_project_of(state_dir, root), layer_path(state_dir, &canonical).exists())))
    })
    .map_err(failure)?;
    let Some((record, had_layer)) = snapshot else {
        return Ok(GoneTeardown::Present);
    };
    release(&canonical).map_err(|m| format!("could not release {}: {m}", root.display()))?;
    match record {
        Some(rec) => settle_project_if_unchanged(state_dir, &rec, || {
            Ok(if is_absent(root) { RecordSettlement::Remove } else { RecordSettlement::Keep })
        })
        .map(|outcome| match outcome {
            SettleOutcome::Removed => GoneTeardown::Removed,
            other => GoneTeardown::Kept(other),
        }),
        None if had_layer => with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
            if is_absent(root) && registered_project_of(state_dir, root).is_none() {
                store_layer(state_dir, &canonical, None)?;
                Ok(GoneTeardown::LayerRemoved)
            } else {
                Ok(GoneTeardown::LayerKept)
            }
        }),
        None => Ok(GoneTeardown::NothingRegistered),
    }
    .map_err(failure)
}
