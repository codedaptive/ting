use std::path::Path;

use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use crate::registry::{drop_marker, register_over_deferred, ProjectKind, RegisteredProject};
use ::watch_sync::WatchSyncError;

pub(super) fn register_root(
    shared: &ServiceShared,
    root: &str,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> Result<RegisteredProject, WatchSyncError> {
    let state_dir = &shared.options.state_dir;
    let key = HoldKey::of(Path::new(root), folder);
    let root = Path::new(&key.root);
    let registered = register_over_deferred(state_dir, root, base, kind, key.folder.as_deref())
        .map_err(|error| WatchSyncError::Failed(error.to_string()))?;
    let marked = drop_marker(state_dir, root).is_file();
    let replacing = kind == ProjectKind::Overlay && marked;
    if kind == ProjectKind::Index && !marked {
        return Ok(registered);
    }
    let mut state = shared.lock();
    let notes = if replacing {
        super::cancel_index_jobs::cancel_index_jobs(&mut state, &key)
    } else {
        Vec::new()
    };
    state.base_requests.remove(&key);
    let idle = replacing && !state.queue.state().running.iter().any(|job| {
        job.root == key.root && job.folder == key.folder
    }) && state.dropping.insert(key.clone());
    let requested = request_layer_build(&mut state, &key);
    drop(state);
    if idle {
        super::discard_cancelled::discard_cancelled(shared, &key);
        shared.lock().dropping.remove(&key);
    }
    for note in notes {
        shared.log(&note);
    }
    if let Err(error) = requested {
        shared.log(&format!("could not queue the open of {}: {error}", key.root));
    }
    shared.notify();
    Ok(registered)
}
