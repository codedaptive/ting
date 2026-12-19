use std::path::Path;

use crate::Vcs;

pub(super) fn head_at_recorded(vcs: &dyn Vcs, root: &Path, recorded: Option<&str>) -> bool {
    let Some(recorded) = recorded.map(str::trim).filter(|commit| !commit.is_empty()) else {
        return false;
    };
    vcs.revision(root).is_ok_and(|head| head.0.trim() == recorded)
}
