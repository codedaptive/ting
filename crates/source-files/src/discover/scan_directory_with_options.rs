use std::path::Path;

use crate::discover::{scan_directory_with, ScanConfig, ScanSkipStats};
use shared::git::default_vcs;

pub fn scan_directory_with_options(
    root: &Path,
    config: &ScanConfig,
    on_progress: Option<&mut dyn FnMut(usize, &str)>,
    stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    scan_directory_with(&default_vcs(), &crate::DiskFileSource, root, config, on_progress, stats)
}
