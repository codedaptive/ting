//! `release_vanished_roots`: release the holds whose index is gone (fork 4fdda779 teardown.ts `indexVanished` and
//! `releaseVanishedRoots`).

use std::path::Path;

use super::super::hold_key::HoldKey;
use crate::folder::index_folder;
use ::store::location::database_path_in;

/// The fork's `releaseVanishedRoots`, one hold per root and folder: calls `release` on each key in `held` whose root
/// folder, or whose index database in the key's folder, no longer exists (another process tore it down, the worktree
/// was removed, or it was deleted by hand), one at a time, and returns those keys in `held`'s order. A root's hold in
/// another folder whose database is still there is kept. Deletes nothing.
pub(super) fn release_vanished_roots(held: &[HoldKey], release: &dyn Fn(&HoldKey)) -> Vec<HoldKey> {
    held.iter().filter(|key| index_vanished(key)).inspect(|key| release(key)).cloned().collect()
}

/// The fork's `indexVanished`: the root, or its index database in the key's folder, does not exist.
fn index_vanished(key: &HoldKey) -> bool {
    let root = Path::new(&key.root);
    !root.exists() || !database_path_in(root, index_folder(key.folder.as_deref()).as_deref()).exists()
}
