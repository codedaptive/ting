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
    caller_open: bool,
) -> EnsureOutcome {
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    let plain = git_worktree_root(&default_vcs(), root).is_none();
    if let Err(refusal) = admit_cold_build(root, plain, shared.options.home.as_deref()) {
        return refused(key, Some(refusal), replace_abandoned);
    }
    let mut state = shared.lock();
    if state.failed_builds.contains(&key) && (plain || replace_abandoned || !caller_open) {
        return refused(key, None, replace_abandoned);
    }
    if is_rebuild_in_progress_in(root, folder) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !replace_abandoned {
        state.failed_builds.remove(&key);
        return queue_cold_build(shared, state, key, plain, held);
    }
    drop(state);
    match discard_abandoned_root(shared, root, folder) {
        Some(state) => queue_cold_build(shared, state, key, plain, held),
        None => refused_discard_outcome(shared, root, key),
    }
}

fn refused(key: HoldKey, refusal: Option<ColdBuildRefusal>, replace_abandoned: bool) -> EnsureOutcome {
    if replace_abandoned || refusal.as_ref().is_some_and(|refusal| refusal.git) {
        return EnsureOutcome::NoIndex { unbuilt: None };
    }
    EnsureOutcome::NoIndex {
        unbuilt: Some(UnbuiltDirectory { root: key.root, unsafe_reason: refusal.map(|refusal| refusal.reason) }),
    }
}
