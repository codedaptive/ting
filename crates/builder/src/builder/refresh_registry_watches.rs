use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::queue_branch_moves::queue_branch_moves;
use super::recorded_lineage_folders::recorded_lineage_folders;
use super::registry_watch_set::RegistryWatchSet;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::registry::{list_registered_projects, project_layer_of};
use ::repo_state::{folder_watch_paths, read_folder_lineage, VcsError};
use ::shared::git::default_vcs;
use ::watcher::{watch_turned_off, LineageWatch};

pub(super) fn refresh_registry_watches(shared: &Arc<ServiceShared>) {
    let registry = match shared.registry.read() {
        Ok(registry) => registry,
        Err(error) => return shared.log(&format!("could not read the graph registry for its lineage watches: {error}")),
    };
    let state_dir = &shared.options.state_dir;
    let layered: Vec<String> = list_registered_projects(state_dir)
        .into_iter()
        .map(|project| project.root)
        .filter(|root| project_layer_of(state_dir, Path::new(root)).is_some())
        .collect();
    let folders = recorded_lineage_folders(&registry, &layered);
    {
        let state = shared.lock();
        if state.registry_watches.folders == folders && !state.registry_watches.stale {
            return;
        }
    }
    let watches = if watch_turned_off(&(shared.options.watch_options)().watch.probe) {
        Vec::new()
    } else {
        folders.iter().filter_map(|folder| start_recorded_watch(shared, folder)).collect()
    };
    let fresh = RegistryWatchSet { folders: folders.clone(), watches, stale: false };
    let mut state = shared.lock();
    if state.stopping {
        drop(state);
        return;
    }
    let old = std::mem::replace(&mut state.registry_watches, fresh);
    drop(state);
    drop(old.watches);
    let vcs = default_vcs();
    for folder in folders.difference(&old.folders) {
        if shared.lock().stopping {
            return;
        }
        queue_branch_moves(shared, Path::new(folder), &vcs);
    }
}

fn recorded_watch_paths(folder: &str) -> Result<Vec<PathBuf>, VcsError> {
    let vcs = default_vcs();
    read_folder_lineage(&vcs, Path::new(folder)).and_then(|lineage| folder_watch_paths(&vcs, Path::new(folder), &lineage))
}

fn start_recorded_watch(shared: &Arc<ServiceShared>, folder: &str) -> Option<LineageWatch> {
    let paths = recorded_watch_paths(folder)
        .map_err(|error| shared.log(&format!("could not read the recorded lineage watch paths for {folder}: {error:?}")))
        .ok()?;
    if paths.is_empty() {
        return None;
    }
    let weak = Arc::downgrade(shared);
    let watched = folder.to_owned();
    let started = paths.clone();
    let on_change = move || {
        let Some(shared) = weak.upgrade() else { return };
        let moved_lineage = recorded_watch_paths(&watched).map_or(true, |now| now != started);
        let mut state = shared.lock();
        state.registry_watches.stale |= moved_lineage;
        let skip = state.stopping || held_watch_covers(&state, &watched);
        drop(state);
        if !skip {
            queue_branch_moves(&shared, Path::new(&watched), &default_vcs());
        }
    };
    match LineageWatch::start(&paths, on_change) {
        Ok(watch) => {
            shared.log(&format!("Recorded lineage watch active for {folder}"));
            Some(watch)
        }
        Err(error) => {
            shared.log(&format!("could not start the recorded lineage watch for {folder}: {error:?}"));
            None
        }
    }
}

fn held_watch_covers(state: &ServiceState, folder: &str) -> bool {
    state
        .holds
        .iter()
        .any(|(key, hold)| key.root == folder && hold.lineage.is_some() && state.is_live(key, hold.generation))
}
