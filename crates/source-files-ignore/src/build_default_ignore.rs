//! `build_default_ignore`: the matcher every scan of a repo root starts from.

use std::path::Path;

use crate::build_default_ignore_with::build_default_ignore_with;
use crate::default_ignore::DefaultIgnore;
use shared::git::default_vcs;

/// The fork's `buildDefaultIgnore`: the built-in defaults, then the root `.gitignore`, `.git/info/exclude` and
/// `core.excludesFile` of `root`, so a negation there (`!vendor/`) overrides a default and the scope matches
/// `git ls-files --exclude-standard`. Used by both enumeration paths, so the defaults apply with or without git and
/// to tracked files too.
pub fn build_default_ignore(root: &Path) -> DefaultIgnore {
    build_default_ignore_with(&default_vcs(), root)
}
