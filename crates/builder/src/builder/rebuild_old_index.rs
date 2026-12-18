use super::base_index_ready::base_index_ready;
use super::layer_catch_up::layer_catch_up;
use super::overlay_over_clone::overlay_over_clone;
use super::service_shared::ServiceShared;
use crate::registry::{layer_path, project_layer_of, ProjectKind};
use ::index::{discard_project_index, IndexResult};
use ::shared::git::canonical_path;
use ::watch_sync::WatchSyncError;
use std::path::Path;

pub(super) fn rebuild_old_index(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    db: &Path,
) -> Result<Option<IndexResult>, WatchSyncError> {
    let state_dir = &shared.options.state_dir;
    let existing = project_layer_of(state_dir, root);
    let fresh = existing.is_none();
    let layer = existing.or_else(|| {
        match layer_path(state_dir, &canonical_path(root).to_string_lossy()).try_exists() {
            Ok(false) => overlay_over_clone(shared, root, folder),
            _ => None,
        }
    });
    if let Some(warning) = discard_project_index(db).map_err(|e| WatchSyncError::Failed(e.to_string()))? {
        shared.log(&format!("{}: {warning}", root.display()));
    }
    let Some(layer) = layer.filter(|l| l.kind == ProjectKind::Overlay) else {
        return Ok(None);
    };
    if fresh && !base_index_ready(Path::new(&layer.base), folder) {
        return Err(WatchSyncError::LockUnavailable(format!(
            "the base {} of {} has no finished index yet; its layer is built when it has",
            layer.base,
            root.display()
        )));
    }
    let (_store, sync) = layer_catch_up(shared, root, folder, &layer, false)?;
    let Some(mut sync) = sync else {
        return Err(WatchSyncError::Failed(format!("no layer built for {}", root.display())));
    };
    sync.extraction.warnings.extend(sync.warnings);
    sync.extraction.success = sync.success;
    Ok(Some(sync.extraction))
}
