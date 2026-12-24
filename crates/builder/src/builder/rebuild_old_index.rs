use super::hold_key::HoldKey;
use super::job_deadline_at::job_deadline_at;
use super::queue_cold_build::enqueue_cold_build;
use super::layer_catch_up::layer_catch_up;
use super::overlay_over_clone::overlay_over_clone;
use super::service_shared::ServiceShared;
use crate::registry::{layer_path, project_layer_of, ProjectKind};
use ::index::IndexResult;
use ::shared::git::canonical_path;
use ::watch_sync::WatchSyncError;
use std::ops::ControlFlow;
use std::path::Path;

pub(super) fn rebuild_old_index(
    shared: &ServiceShared,
    id: &str,
    root: &Path,
    folder: Option<&str>,
    db: Option<&Path>,
) -> Result<ControlFlow<String, Option<IndexResult>>, WatchSyncError> {
    let state_dir = &shared.options.state_dir;
    let layer = project_layer_of(state_dir, root).or_else(|| {
        db?;
        match layer_path(state_dir, &canonical_path(root).to_string_lossy()).try_exists() {
            Ok(false) => overlay_over_clone(shared, root, folder),
            _ => None,
        }
    });
    let overlay = layer.filter(|l| l.kind == ProjectKind::Overlay);
    let hand_over = overlay.is_some() && !shared.lock().queue.on_overlay(id);
    let Some(layer) = overlay else {
        return Ok(ControlFlow::Continue(None));
    };
    if hand_over {
        let key = HoldKey::of(root, folder);
        let mut state = shared.lock();
        if state.cancelled(id) {
            return Err(WatchSyncError::Failed(format!("the rebuild of {} was stopped", key.root)));
        }
        return enqueue_cold_build(&mut state, &key, false).map(ControlFlow::Break);
    }
    let deadline_ms = job_deadline_at(&shared.lock().job_clocks, id);
    let flag = shared.lock().cancellations.get(id).cloned();
    let (_store, sync) = layer_catch_up(shared, root, folder, &layer, false, flag.as_deref(), deadline_ms)?;
    let Some(mut sync) = sync else {
        return Err(WatchSyncError::Failed(format!("no layer built for {}", root.display())));
    };
    sync.extraction.warnings.extend(sync.warnings);
    sync.extraction.success = sync.success;
    Ok(ControlFlow::Continue(Some(sync.extraction)))
}
