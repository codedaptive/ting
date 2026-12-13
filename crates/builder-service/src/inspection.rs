use crate::service::BuilderService;
use builder_ensure::seed_worktree;
use builder_holds::{freshness_of, HoldKey};
use builder_protocol::{BuilderFreshness, SeedOutcome};
use std::path::Path;

impl BuilderService {
    /// `freshness_in` of `root` in the default index folder.
    pub fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }
}

impl BuilderService {
    /// The watcher state of the hold of `root` (any spelling of it) in the index folder `folder` (None: the default
    /// folder), as a `freshness` push would carry it; `None` when that index is not held or its release has begun. A
    /// hold of the root in another folder is another hold (SPEC rule 39).
    pub fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<BuilderFreshness> {
        let key = HoldKey::of(root, folder);
        let state = self.shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed).map(|hold| freshness_of(&key.root, hold))
    }
}

impl BuilderService {
    /// `seed_worktree_in` of `project_path` in the default index folder.
    pub fn seed_worktree(&self, project_path: &Path) -> SeedOutcome {
        self.seed_worktree_in(project_path, None)
    }
}

impl BuilderService {
    /// Seeds the worktree `project_path` is in from its nearest sibling worktree indexed in `folder` (None: the default
    /// folder; source and target are both that folder's, SPEC rule 39) on this service's job runner and answers how
    /// that went, as a `seedWorktree` request does (see `seed_worktree`): for a caller with the service in its own
    /// process. Blocks until the seed, cold build or discard already under way for the root in that folder has ended;
    /// if a discard's caller queued a seed or cold build for it, it also waits for that job, then answers. It never
    /// queues a cold build. As for every job this service runs, the caller holds the state folder's `builder.pid`
    /// (`BuilderService::start`); a process with no builder running uses `BuilderClient::seed_worktree_in`, whose builder
    /// process takes it.
    pub fn seed_worktree_in(&self, project_path: &Path, folder: Option<&str>) -> SeedOutcome {
        seed_worktree(&self.shared, project_path, folder)
    }
}
