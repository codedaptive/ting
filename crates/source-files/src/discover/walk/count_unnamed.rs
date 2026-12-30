use std::collections::HashSet;
use std::path::Path;

use super::is_unnamed_source_with::is_unnamed_source_with;
use crate::discover::{tally_skip, ScanConfig, ScanSkipStats};
use ::shared::FileSource;

pub(in crate::discover) fn count_unnamed(
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    key: (String, usize),
    directory: bool,
    classification: Option<&str>,
    raw: Option<&Path>,
    unnamed_held: &mut HashSet<(String, usize)>,
    stats: &mut ScanSkipStats,
) {
    match classification {
        None if !directory => stats.passed_over_data += 1,
        Some(path) if !directory && !is_unnamed_source_with(files, path, raw, Some(&config.overrides), Some(root)) => {
            tally_skip(Some(stats), path);
        }
        _ if unnamed_held.insert(key) => stats.not_indexed_unnamed += 1,
        _ => {}
    }
}
