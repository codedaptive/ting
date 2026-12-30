use std::path::Path;

use ccvcslib::Vcs;

pub(in crate::discover) fn list_ignored_dirs(vcs: &dyn Vcs, repo_dir: &Path) -> Option<Vec<String>> {
    Some(
        vcs.ignored_folders(repo_dir)
            .ok()?
            .into_iter()
            .map(|entry| entry.to_string_lossy().into_owned())
            .filter(|entry| entry.ends_with('/'))
            .collect(),
    )
}
