use shared_paths::canonical_path;
use vcs_worktree::root_by_stat;
use shared_paths::sensitive_path::{unsafe_index_root_reason, validate_project_path_with_home};
use std::path::Path;

/// `Ok(())` when a cold build may write the index folder into `root`, else why it may not (`ColdBuildRefusal`, its `git`
/// set only for a plain root now inside git), checked in the fork's order: `root` must still resolve to itself (a key
/// is canonical when it is queued, so a root swapped for a link since then names another directory); a `plain` root
/// (a directory with no git at or above it when queued) must still have none; it must not be an unsafe index root
/// (the filesystem root, the home directory or a parent of it); and it must be an existing directory that is not
/// sensitive. The home is `home`. Reads the filesystem, never writes it.
pub fn admit_cold_build(vcs: &dyn ccvcslib::Vcs, root: &Path, plain: bool, home: Option<&Path>) -> Result<(), ColdBuildRefusal> {
    let refused = |reason: String| ColdBuildRefusal { git: false, reason };
    let real = canonical_path(root);
    if real != root {
        let (root, real) = (root.display(), real.display());
        return Err(refused(format!("{root} now resolves to {real}, not {root} as when the build was approved")));
    }
    if plain && root_by_stat(vcs, root).is_some() {
        let reason = format!("{} is now inside a git repository", root.display());
        return Err(ColdBuildRefusal { git: true, reason });
    }
    if let Some(reason) = unsafe_index_root_reason(root, home) {
        return Err(refused(reason.to_string()));
    }
    validate_project_path_with_home(root, home).map_or(Ok(()), |reason| Err(refused(reason)))
}

/// A refused cold build. `git` is the fork's `why === 'git'`: a plain root (no git at or above it when it was
/// queued) that is now inside a git repository; `ensure` answers a bare `none` for it (seed.ts:1027), since a
/// root inside git is the worktree rule's to build. `git` is false for every other refusal (the root moved, an
/// unsafe index root, a sensitive or missing directory). `reason` is the text a caller shows or logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColdBuildRefusal {
    pub git: bool,
    pub reason: String,
}
