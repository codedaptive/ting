//! `project_common_dir`: the git common dir `project pin` records for a root (spec rule 11).

use ::builder::registry::registered_project_of;
use vcs_worktree::common_dir;
use std::path::Path;

/// The git common dir to record for `root`: the one its registry record already holds, else `common_dir`'s
/// (lossy as a string), and `None` outside git. A pin's registration records it; `project list` shows it as `repo`, and
/// nothing else in this tree reads it (spec rule 11, Cleanup, does not name it).
pub(super) fn project_common_dir(state_dir: &Path, root: &Path) -> Option<String> {
    registered_project_of(state_dir, root)
        .and_then(|rec| rec.common_dir)
        .or_else(|| common_dir(&shared_git::default_vcs(), root).map(|dir| dir.to_string_lossy().into_owned()))
}
