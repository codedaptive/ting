use super::layer_catch_up::layer_catch_up;
use super::service_shared::ServiceShared;
use crate::registry::{project_layer_of, ProjectKind};
use ::index::{discard_project_index, IndexResult};
use ::watch_sync::WatchSyncError;
use std::path::Path;

pub(super) fn rebuild_old_index(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    db: Option<&Path>,
) -> Result<Option<IndexResult>, WatchSyncError> {
    let layer = project_layer_of(&shared.options.state_dir, root);
    if let Some(db) = db {
        if let Some(warning) = discard_project_index(db).map_err(|e| WatchSyncError::Failed(e.to_string()))? {
            shared.log(&format!("{}: {warning}", root.display()));
        }
    }
    let Some(layer) = layer.filter(|l| l.kind == ProjectKind::Overlay) else {
        return Ok(None);
    };
    let (_store, sync) = layer_catch_up(shared, root, folder, &layer, false)?;
    let Some(mut sync) = sync else {
        return Err(WatchSyncError::Failed(format!("no layer built for {}", root.display())));
    };
    sync.extraction.warnings.extend(sync.warnings);
    sync.extraction.success = sync.success;
    Ok(Some(sync.extraction))
}
