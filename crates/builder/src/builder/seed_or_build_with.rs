//! `seed_or_build_with`: the seed half of the fork's `seedOrBuild` (`4fdda779 seed.ts:1044-1092`), with its
//! worktree-and-source lookup given.

use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::discard_abandoned_root::discard_abandoned_root;
use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_seed::queue_seed;
use super::refused_discard_outcome::refused_discard_outcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::folder::index_folder;
use crate::registry::{copy_in_applies, project_layer_of, ProjectKind};
use ::store::location::is_initialized_in;

/// `seed_or_build` with the worktree-and-source lookup (`find`) given: seed_or_build passes the git lookup, tests
/// pass fakes. Every hold, seed and index below is of the index folder `folder` (None: the default folder). The
/// nearest folder at or above `path` with any layer record (`project_layer_of`) decides: when that record is an
/// overlay, the folder is held (`hold_indexed`) before any lookup, since its open builds the overlay, so it is never
/// copied in or cold-built; when it is index-kind, nothing is held here, `copy_in_applies` refuses its worktree
/// below, and the caller cold-builds.
/// Otherwise, with a sibling to copy and `replace_abandoned`, the worktree's abandoned index is discarded right
/// before the seed is queued, under the lock the discard answers (`discard_abandoned_root`, `4fdda779
/// seed.ts:1065-1067`); a refused discard answers `refused_discard_outcome` and queues nothing.
pub(super) fn seed_or_build_with(
    shared: &ServiceShared,
    path: &Path,
    folder: Option<&str>,
    replace_abandoned: bool,
    find: &dyn Fn(&Path) -> Option<(PathBuf, PathBuf)>,
) -> Option<EnsureOutcome> {
    let state_dir = &shared.options.state_dir;
    let nearest_layer =
        path.ancestors().find_map(|dir| project_layer_of(state_dir, dir).map(|layer| (dir, layer.kind)));
    if let Some((layer_root, ProjectKind::Overlay)) = nearest_layer {
        return Some(hold_indexed(shared, layer_root, HoldKey::of(layer_root, folder)));
    }
    let (worktree, source) = find(path)?;
    // Any other folder with a layer file (an index-kind layer, or one that cannot be read) never takes the copy-in
    // path either.
    if !copy_in_applies(&shared.options.state_dir, &worktree) {
        return None;
    }
    let key = HoldKey::of(&worktree, folder);
    if !replace_abandoned {
        return Some(run_seed(shared, shared.lock(), &worktree, key, &source));
    }
    Some(match discard_abandoned_root(shared, &worktree, folder) {
        Some(state) => run_seed(shared, state, &worktree, key, &source),
        None => refused_discard_outcome(shared, &worktree, key),
    })
}

fn run_seed<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    worktree: &Path,
    key: HoldKey,
    source: &Path,
) -> EnsureOutcome {
    if state.building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    let id = match queue_seed(shared, &mut state, &key, source) {
        Ok(id) => id,
        Err(e) => {
            state.open_intents.remove(&key);
            drop(state);
            shared.log(&format!("could not queue the seed of {} from {}: {e}", key.root, source.display()));
            return EnsureOutcome::NoIndex { worktree: Some(key.root), unbuilt: None };
        }
    };
    let folder = key.folder.as_deref();
    let root = key.root.clone();
    let deadline = Instant::now() + shared.options.timing.open_wait;
    let (state, outcome) = await_job_until(shared, state, &id, Some(deadline), &|_| None);
    if state.queue.find_queued(|job| job.id == id).is_some() {
        return EnsureOutcome::Building { root };
    }
    drop(state);
    match outcome {
        Ok(_) => match hold_root(shared, worktree, folder) {
            HoldResult::Rebuilding => EnsureOutcome::Building { root },
            HoldResult::Held | HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root },
        },
        Err(_) => {
            let worktree = (!is_initialized_in(worktree, index_folder(folder).as_deref())).then_some(root);
            EnsureOutcome::NoIndex { worktree, unbuilt: None }
        }
    }
}
