//! `walk_up_steps`: how many parent directories lie between a project directory and the file-system root.

use std::path::{Component, Path};

use resolve_base_paths::lexical_normalize;

/// The number of names in `root.join(from_dir)` made absolute with `.` and `..` collapsed lexically by
/// `lexical_normalize` (`..` at the file-system root stays there, as `path.resolve` does): the steps a `path.dirname`
/// walk takes from that directory before `dirname(dir) === dir` stops it (fork path-aliases.ts:173-174). None only
/// when the path cannot be made absolute.
pub(super) fn walk_up_steps(root: &Path, from_dir: &str) -> Option<usize> {
    let path = lexical_normalize(&std::path::absolute(root.join(from_dir)).ok()?);
    Some(path.components().filter(|c| matches!(c, Component::Normal(_))).count())
}
