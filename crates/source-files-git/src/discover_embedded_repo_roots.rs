//! `discover_embedded_repo_roots`: every embedded repo root below a git root.

use std::path::Path;

use crate::discover_embedded_repo_roots_with::discover_embedded_repo_roots_with;
use source_files_paths::ScanConfig;
use shared::git::default_vcs;

/// The fork's `discoverEmbeddedRepoRoots`: the embedded repo roots below `root` (root-relative, trailing slash),
/// found the way the scan finds them, recursively: untracked clones, tracked gitlinks with a checkout that the scope
/// rules keep, and the repos under ignored folders the project opted in (`include_ignored`); otherwise `.gitignore`
/// is respected. Below each folder git lists, the nested search does not enter the index folders (`.ccting`, every
/// `.ccting-*`, `.codegraph`, every `.codegraph-*`, and `config.index_folder`); a listed folder is searched whatever
/// its name, as the fork's is. Empty for a root git does not know: the directory walk reaches nested repos there
/// itself.
pub fn discover_embedded_repo_roots(root: &Path, config: &ScanConfig) -> Vec<String> {
    discover_embedded_repo_roots_with(&default_vcs(), root, config)
}
