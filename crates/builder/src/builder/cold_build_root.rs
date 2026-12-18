use std::path::Path;

use super::admit_cold_build::admit_cold_build;
use super::cold_build_refusal::ColdBuildRefusal;
use super::discard_abandoned_root::discard_abandoned_root;
use super::hold_key::HoldKey;
use super::refused_discard_outcome::refused_discard_outcome;
use super::service_shared::ServiceShared;
use super::queue_cold_build::queue_cold_build;
use super::{EnsureOutcome, UnbuiltDirectory};
use crate::folder::is_rebuild_in_progress_in;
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
    let state = shared.lock();
    if is_rebuild_in_progress_in(root, folder) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !replace_abandoned {
        return queue_cold_build(shared, state, key, plain, held);
    }
    drop(state);
    match discard_abandoned_root(shared, root, folder) {
        Some(state) => queue_cold_build(shared, state, key, plain, held),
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
