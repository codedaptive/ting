//! `BlockOwner`: which hook blocks belong to the project being installed, removed or checked.

use std::cell::OnceCell;
use std::path::Path;

use crate::root_key::root_key;
use ::repo_state::Vcs;

/// The fork's `ownerFor`: the block naming the project's root, and, for the working copy's top-level project only,
/// a block that names no root (which syncs from the folder git runs hooks in). The
/// working-copy root is asked of `vcs` once, and only when such a block is met.
pub(super) struct BlockOwner<'a> {
    pub(super) vcs: &'a dyn Vcs,
    pub(super) project_root: &'a Path,
    /// The project's `root_key`.
    pub(super) root: String,
    /// The working copy's root as a `root_key`, once asked.
    pub(super) toplevel: OnceCell<Option<String>>,
}

impl<'a> BlockOwner<'a> {
    /// Keys the project by its `root_key`; `vcs` is not asked anything until a rootless block needs the toplevel.
    pub(super) fn new(vcs: &'a dyn Vcs, project_root: &'a Path) -> Self {
        BlockOwner { vcs, project_root, root: root_key(project_root), toplevel: OnceCell::new() }
    }
}

impl BlockOwner<'_> {
    /// Whether a block naming `block_root` (`None` for a block that names no root) is this project's.
    pub(super) fn owns(&self, block_root: Option<&str>) -> bool {
        match block_root {
            Some(root) => root == self.root,
            None => {
                let toplevel = self
                    .toplevel
                    .get_or_init(|| self.vcs.working_copy_root(self.project_root).ok().map(|top| root_key(&top)));
                toplevel.as_deref() == Some(self.root.as_str())
            }
        }
    }
}
