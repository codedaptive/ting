use crate::seed_or_build_with::seed_or_build_with;
use builder_folder::is_rebuild_in_progress_in;
use builder_holds::{HoldKey, ServiceShared, ServiceState};
use builder_protocol::EnsureOutcome;
use builder_queue::JobKind;
use builder_seed::sibling_indexes;
use repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance};
use shared::git::default_vcs;
use std::path::{Path, PathBuf};

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index in `folder` (None: the
/// default folder) that may be seeded from. A sibling another live process is rebuilding in that folder
/// (`is_rebuild_in_progress_in`) is not a source, nor is one whose index is an overlay (`is_seed_source`); one
/// indexed only under another folder name has no index here. It takes no service lock, so the caller must not hold
/// one across its slow git calls.
pub(crate) fn nearest_source(path: &Path, folder: Option<&str>) -> Option<(PathBuf, PathBuf)> {
    let vcs = default_vcs();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|p| is_rebuild_in_progress_in(p, folder), folder);
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}

/// Under the caller's lock (`state`), queues a `Seed` job of `key`'s root and folder that also reads `source` (its
/// index in the same folder; so the source's removal waits for the copy), counts `key` as building and announces the change; gives the job's id, or the queue
/// error as text. The caller keeps its guard, so it can wait for the job before the job can finish.
pub(crate) fn queue_seed(
    shared: &ServiceShared,
    state: &mut ServiceState,
    key: &HoldKey,
    source: &Path,
) -> Result<String, String> {
    let also = [source.to_string_lossy().into_owned()];
    let id = state
        .queue
        .enqueue_with_also_roots(JobKind::Seed, &key.root, key.folder.as_deref(), &[], &also)
        .map_err(|e| e.to_string())?;
    state.building.insert(key.clone());
    shared.notify();
    Ok(id)
}

/// Seeds the git worktree `path` is in from its nearest sibling worktree indexed in `folder` (None: the default
/// folder; the seed's source and target are both that folder's), as a `Seed` job, and answers for
/// it; `None` when seeding does not apply (no sibling to copy, the copy-in path refused), so the caller goes on to
/// the cold build. A path whose nearest folder at or above it with a layer record has an overlay record is held
/// instead, whatever siblings exist: its open builds the overlay (`seed_or_build_with`). With `replace_abandoned`,
/// the worktree's abandoned index is discarded right before the seed is queued (`seed_or_build_with`). The seed is
/// waited for at most the open wait. One that finishes within it answers `ready` once the worktree is held (there is
/// no `seeded` kind: the fork's server reads `seeded` as `ready`, client.ts:471), or `building` when a rebuild
/// holds it; one still queued or running when the wait ends answers `building`, as does a worktree whose seed or
/// cold build is already under way. A seed that failed answers `none`, naming the worktree unless another process
/// gave it an index meanwhile (seed.ts:1080, 1091); the seed job logs the failure, not this wait. With a sibling to
/// copy, a cold build is never queued (seed.ts:1084-1090), and no failed build is recorded, so the next call tries
/// the copy again.
pub(crate) fn seed_or_build(
    shared: &ServiceShared,
    path: &Path,
    folder: Option<&str>,
    replace_abandoned: bool,
) -> Option<EnsureOutcome> {
    seed_or_build_with(shared, path, folder, replace_abandoned, &|path| nearest_source(path, folder))
}
