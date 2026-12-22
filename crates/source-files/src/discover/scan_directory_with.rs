use std::path::Path;

use ::shared::FileSource;
use crate::discover::git_visible_files;
use crate::discover::scan_directory_walk;
use crate::discover::tally_skip;
use crate::discover::ScanConfig;
use crate::discover::ScanSkipStats;
use crate::is_source_file_with;
use shared::git::default_vcs;

pub fn scan_directory_with(
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    mut on_progress: Option<&mut dyn FnMut(usize, &str)>,
    mut stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let vcs = default_vcs();
    let Some(visible) = git_visible_files(&vcs, files, root, config, stats.as_deref_mut()) else {
        return scan_directory_walk(&vcs, files, root, config, on_progress, stats);
    };
    let mut indexed = Vec::new();
    for file in visible {
        if !is_source_file_with(files, &file, Some(&config.overrides), Some(root)) {
            tally_skip(stats.as_deref_mut(), &file);
            continue;
        }
        indexed.push(file);
        if let Some(progress) = on_progress.as_deref_mut() {
            progress(indexed.len(), &indexed[indexed.len() - 1]);
        }
    }
    indexed
}
