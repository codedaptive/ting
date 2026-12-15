//! `scan_index_paths`: discovery's raw listing and synchronous scanning reports for a cold build.

use std::path::Path;

use index_data::{IndexPhase, IndexProgress};
use source_api::SourceDiscovery;
use ::shared_model::ScanConfig;
use ::source_data::ScanSkipStats;

/// Reports the start, then forwards discovery's accepted-file reports without sorting or rescanning.
/// Discovery owns visibility and skip accounting: its fallback final include union adds neither reports nor
/// tallies, while git-side includes participate in the acceptance loop. Keep that boundary rather than rescan.
pub(super) fn scan_index_paths(
    root: &Path,
    config: &ScanConfig,
    progress: &mut dyn FnMut(&IndexProgress),
    stats: &mut ScanSkipStats,
) -> Vec<String> {
    progress(&IndexProgress {
        phase: IndexPhase::Scanning,
        current: 0,
        total: 0,
        current_file: None,
    });
    let mut on_progress = |current, path: &str| {
        progress(&IndexProgress {
            phase: IndexPhase::Scanning,
            current,
            total: 0,
            current_file: Some(path.to_string()),
        });
    };
    source_files::DiskSource.scan_directory_with_options(root, config, Some(&mut on_progress), Some(stats))
}
