//! `cold_build_root`: the cold half of the fork's `seedOrBuild`, for a root with no sibling to seed from
//! (`4fdda779 seed.ts:1095-1106`).

use std::path::Path;
use std::sync::MutexGuard;

use super::admit_cold_build::admit_cold_build;
use super::build_size_of::build_size_of;
use super::cold_build_refusal::ColdBuildRefusal;
use super::discard_abandoned_root::discard_abandoned_root;
use super::hold_key::HoldKey;
use super::refused_discard_outcome::refused_discard_outcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{EnsureOutcome, UnbuiltDirectory};
use crate::folder::is_rebuild_in_progress_in;
use crate::BuildSize;
use ::repo_state::git_worktree_root;
use ::shared::git::default_vcs;

pub(super) fn cold_build_root(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    replace_abandoned: bool,
    held: bool,
) -> EnsureOutcome {
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    let plain = git_worktree_root(&default_vcs(), root).is_none();
    let failed = || shared.lock().failed_builds.contains(&key);
    if !plain && failed() {
        return refused(key, None, replace_abandoned, plain);
    }
    if let Err(refusal) = admit_cold_build(root, plain, shared.options.home.as_deref()) {
        return refused(key, Some(refusal), replace_abandoned, plain);
    }
    if plain && failed() {
        return refused(key, None, replace_abandoned, plain);
    }
    let size = build_size_of(&default_vcs(), root);
    let state = shared.lock();
    if is_rebuild_in_progress_in(root, folder) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !replace_abandoned {
        return queue_cold_build(shared, state, key, plain, held, size);
    }
    drop(state);
    match discard_abandoned_root(shared, root, folder) {
        Some(state) => queue_cold_build(shared, state, key, plain, held, size),
        None => refused_discard_outcome(shared, root, key),
    }
}

/// The answer when the root of `key` is not built: its build failed (`refusal` none) or the admission refused it. With
/// an abandoned index, which is kept, `none` with no not-indexed guidance (`4fdda779 seed.ts:1060`), as is a plain
/// root refused for being inside git now (`ColdBuildRefusal::git`, seed.ts:1027: it is the worktree rule's to
/// build); else a root in a git worktree (not `plain`) answers `none` naming it (the not-indexed guidance), and a
/// plain directory `none` with the root and why it was refused, if it was.
fn refused(key: HoldKey, refusal: Option<ColdBuildRefusal>, replace_abandoned: bool, plain: bool) -> EnsureOutcome {
    let key = key.root;
    if replace_abandoned || refusal.as_ref().is_some_and(|refusal| refusal.git) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    if !plain {
        return EnsureOutcome::NoIndex { worktree: Some(key), unbuilt: None };
    }
    EnsureOutcome::NoIndex {
        worktree: None,
        unbuilt: Some(UnbuiltDirectory { root: key, unsafe_reason: refusal.map(|refusal| refusal.reason) }),
    }
}

fn queue_cold_build(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    key: HoldKey,
    plain: bool,
    held: bool,
    size: BuildSize,
) -> EnsureOutcome {
    if !held && state.building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    match state.queue.enqueue_cold_build(&key.root, key.folder.as_deref(), size) {
        Ok(_) => {
            if plain {
                state.plain_cold_builds.insert(key.clone());
            }
            state.building.insert(key.clone());
            shared.notify();
            EnsureOutcome::Building { root: key.root }
        }
        Err(e) => {
            if !state.building.contains(&key) {
                state.open_intents.remove(&key);
            }
            drop(state);
            shared.log(&format!("could not queue the cold build of {}: {e}", key.root));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
