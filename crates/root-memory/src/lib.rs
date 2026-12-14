//! Checkout markers, linked directories and initialized indexes in an in-memory tree.
use root_api::RootProbe;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// A marker without a shared store represents a checkout Git cannot identify.
#[derive(Default)]
pub struct MemoryRoots {
    pub checkouts: BTreeMap<PathBuf, Option<PathBuf>>,
    pub aliases: BTreeMap<PathBuf, PathBuf>,
    pub indexes: BTreeSet<(PathBuf, Option<String>)>,
}

impl RootProbe for MemoryRoots {
    fn canonical(&self, path: &Path) -> PathBuf {
        for prefix in path.ancestors() {
            if let Some(target) = self.aliases.get(prefix) {
                return target.join(path.strip_prefix(prefix).unwrap());
            }
        }
        path.to_owned()
    }

    fn common_dir(&self, path: &Path) -> Option<PathBuf> {
        self.checkouts.get(&self.marker_root(&self.canonical(path))?)?.clone()
    }

    fn worktree(&self, path: &Path) -> Option<PathBuf> {
        let root = self.marker_root(&self.canonical(path))?;
        self.checkouts.get(&root)?.as_ref().map(|_| root)
    }

    fn marker_root(&self, path: &Path) -> Option<PathBuf> {
        path.ancestors().find(|p| self.checkouts.contains_key(*p)).map(Path::to_owned)
    }

    fn not_nested(&self, path: &Path, ancestor: &Path) -> bool {
        self.common_dir(path).is_some_and(|dir| self.common_dir(ancestor).as_ref() == Some(&dir))
    }

    fn initialized(&self, root: &Path, folder: Option<&str>) -> bool {
        self.indexes.contains(&(self.canonical(root), folder.map(str::to_owned)))
    }
}
