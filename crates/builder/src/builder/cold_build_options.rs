use std::path::Path;

use ::index::{IndexOptions, COLD_BUILD_FILES_PER_BATCH};
use ::repo_state::git::Vcs;
use ::watcher::project_index::project_scan_config_in;

pub fn cold_build_options<'a>(root: &Path, folder: Option<&str>, git: &'a dyn Vcs) -> IndexOptions<'a> {
    IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        scan: folder.map(|name| project_scan_config_in(root, name)),
        git: Some(git),
        ..IndexOptions::default()
    }
}
