use std::path::Path;

use crate::discover::normalize_path;
use ccvcslib::Vcs;

pub(in crate::discover) fn list_git_ignored_directories(vcs: &dyn Vcs, root: &Path) -> Option<Vec<String>> {
    Some(
        vcs.ignored_folders(root)
            .ok()?
            .iter()
            .map(|raw| {
                let entry = normalize_path(&raw.to_string_lossy());
                if entry.ends_with('/') { entry } else { format!("{entry}/") }
            })
            .collect(),
    )
}
