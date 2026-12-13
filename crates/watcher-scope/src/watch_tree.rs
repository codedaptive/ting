//! `WatchTree`: the folders in scope and the ones that need a watch of their own.

use std::collections::HashMap;
use std::path::PathBuf;

/// `walk_watch_tree`'s answer. Paths are logical (as reached from the root, through links); each maps to its real
/// folder.
#[derive(Debug, Default)]
pub struct WatchTree {
    /// Every folder in scope, so a later event can tell a known folder (removed, or a link retargeted) from a file.
    pub dirs: HashMap<PathBuf, PathBuf>,
    /// The folders to watch, in walk order (root first): all of them on Linux, only linked ones where the root's
    /// recursive stream covers the rest.
    pub desired: Vec<(PathBuf, PathBuf)>,
}
