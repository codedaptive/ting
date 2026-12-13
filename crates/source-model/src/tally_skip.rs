//! `tally_skip`: add one rejected file to an optional caller-owned extension tally.

use crate::is_code_file;
use source_data::ScanSkipStats;

/// Keys the file by Node's `path.extname` rules, not the language lookup's whole-path last-dot rule, and adds it to
/// `passed_over_code` or `passed_over_data` by `is_code_file`. A name with no extension, or only a leading dot,
/// counts nothing anywhere.
pub fn tally_skip(stats: Option<&mut ScanSkipStats>, rel: &str) {
    let Some(stats) = stats else {
        return;
    };
    let name = rel.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let Some(dot) = name.rfind('.') else {
        return;
    };
    if dot == 0 || name == ".." {
        return;
    }
    *stats
        .unsupported_by_extension
        .entry(name[dot..].to_lowercase())
        .or_default() += 1;
    if is_code_file(rel) {
        stats.passed_over_code += 1;
    } else {
        stats.passed_over_data += 1;
    }
}
