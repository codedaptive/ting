use ::repo_state::Vcs;
use std::path::Path;

pub(super) fn skips_change_count(nothing_pending: bool, vcs: &dyn Vcs, root: &Path, recorded: Option<&str>) -> bool {
    let Some(recorded) = recorded.map(str::trim).filter(|recorded| !recorded.is_empty()) else {
        return false;
    };
    nothing_pending && vcs.revision(root).is_ok_and(|head| head.0.trim() == recorded)
}
