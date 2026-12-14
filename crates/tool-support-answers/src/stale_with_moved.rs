//! `stale_with_moved`: an answer's stale files, then the used files that differ since the revision the index records.

use shared_model::FileRecord;
use tool_protocol::ProjectHandle;

use tool_support_revision::{moved_files, RevisionMove};

/// `stale` followed by the used files that differ from the revision `moved` records (`moved_files`) and are
/// not in `stale` already; `stale` as it is when `moved` is `None` or nothing was used, and then the `Vcs` is not
/// asked (SPEC-codegraph-server rule 55).
pub fn stale_with_moved(
    project: &dyn ProjectHandle,
    mut stale: Vec<String>,
    moved: Option<&RevisionMove>,
    used: &[FileRecord],
) -> Vec<String> {
    if let Some(moved) = moved.filter(|_| !used.is_empty()) {
        for path in moved_files(project.vcs().as_ref(), project.root(), &moved.recorded, used) {
            if !stale.contains(&path) {
                stale.push(path);
            }
        }
    }
    stale
}
