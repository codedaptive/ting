//! Whether one root is pinned in the registry: the server's pin check, which keeps a pinned project from being
//! idle-released.

use builder::registry::{registered_project_of, PROJECT_FLAG_PINNED};
use std::path::Path;

/// True when `root`'s record under `state_dir` carries `PROJECT_FLAG_PINNED`. No record, or one that cannot be
/// read or parsed, is not pinned.
pub fn root_is_pinned(state_dir: &Path, root: &Path) -> bool {
    registered_project_of(state_dir, root).is_some_and(|rec| rec.flags & PROJECT_FLAG_PINNED != 0)
}
