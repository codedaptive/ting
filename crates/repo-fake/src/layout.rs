//! Only configured paths have known answers.

use super::answer;
use repo_api::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FakeRepo {
    pub links: HashMap<PathBuf, Answer<WorktreeLink>>,
    pub watches: HashMap<PathBuf, Answer<Vec<PathBuf>>>,
    pub roots: HashMap<PathBuf, PathBuf>,
    pub stores: HashMap<PathBuf, PathBuf>,
    pub markers: HashMap<PathBuf, PathBuf>,
    pub trees: HashMap<PathBuf, Vec<GitWorktreeEntry>>,
    pub store_roots: HashMap<PathBuf, Vec<PathBuf>>,
    pub distances: HashMap<(String, String), u64>,
    pub nested: HashMap<(PathBuf, PathBuf), NestedVerdict>,
    pub mismatches: HashMap<(PathBuf, PathBuf), WorktreeIndexMismatch>,
    pub locations: HashMap<(PathBuf, Option<PathBuf>), LocatedRepository>,
    pub listings: HashMap<(PathBuf, Vec<PathBuf>), ListingVerdict>,
    pub counts: HashMap<PathBuf, Answer<PendingChangeCounts>>,
    pub measurements: HashMap<PathBuf, Answer<Option<PendingChangeCounts>>>,
}

impl RepositoryPaths for FakeRepo {
    fn worktree_link(&self, dir: &Path) -> Answer<WorktreeLink> {
        answer(self.links.get(dir))
    }

    fn head_watch_paths(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        answer(self.watches.get(dir))
    }

    fn working_copy_root(&self, path: &Path) -> Option<PathBuf> {
        self.roots.get(path).cloned()
    }

    fn common_dir(&self, path: &Path) -> Option<PathBuf> {
        self.stores.get(path).cloned()
    }

    fn root_by_stat(&self, path: &Path) -> Option<PathBuf> {
        self.markers.get(path).cloned()
    }
}

impl CommitDistance for FakeRepo {
    fn distance(&self, a: &str, b: &str) -> Option<u64> {
        self.distances
            .get(&(a.into(), b.into()))
            .or_else(|| self.distances.get(&(b.into(), a.into())))
            .copied()
    }
}

impl Worktrees for FakeRepo {
    fn worktrees(&self, path: &Path) -> Option<Vec<GitWorktreeEntry>> {
        self.trees.get(path).cloned()
    }

    fn roots_of_store(&self, store: &Path) -> Option<Vec<PathBuf>> {
        self.store_roots.get(store).cloned()
    }
}

impl RepositoryLayout for FakeRepo {
    fn nested(&self, path: &Path, index: &Path) -> NestedVerdict {
        self.nested
            .get(&(path.into(), index.into()))
            .cloned()
            .unwrap_or(NestedVerdict::Unknown { assumed_nested: None })
    }

    fn mismatch(&self, path: &Path, index: &Path) -> Option<WorktreeIndexMismatch> {
        self.mismatches.get(&(path.into(), index.into())).cloned()
    }

    fn locate(&self, tree: &Path, recorded: Option<&Path>) -> Option<LocatedRepository> {
        self.locations
            .get(&(tree.into(), recorded.map(Path::to_owned)))
            .cloned()
    }

    fn membership(&self, tree: &Path, listed: &[PathBuf]) -> ListingVerdict {
        self.listings
            .get(&(tree.into(), listed.to_vec()))
            .copied()
            .unwrap_or(ListingVerdict::Unchecked)
    }
}

impl IndexChanges for FakeRepo {
    fn count(&self, root: &Path) -> Answer<PendingChangeCounts> {
        answer(self.counts.get(root))
    }

    fn measure(&self, root: &Path) -> Answer<Option<PendingChangeCounts>> {
        answer(self.measurements.get(root))
    }
}
