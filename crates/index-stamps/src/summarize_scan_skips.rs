//! `summarize_scan_skips`: discovery's unsupported-file total and most frequent extensions.

use index_data::UnsupportedExtensionCount;
use ::source_data::ScanSkipStats;
use ::shared_text::locale_compare;

/// Omits a zero tally; otherwise ranks by descending count, then `locale_compare` to match the fork on printable
/// ASCII. Control and non-ASCII suffixes use the shared comparator's code-point fallback (known difference 12).
pub fn summarize_scan_skips(
    stats: &ScanSkipStats,
) -> (Option<usize>, Option<Vec<UnsupportedExtensionCount>>) {
    let total: usize = stats.unsupported_by_extension.values().sum();
    if total == 0 {
        return (None, None);
    }
    let mut top: Vec<UnsupportedExtensionCount> = stats
        .unsupported_by_extension
        .iter()
        .map(|(ext, count)| UnsupportedExtensionCount {
            ext: ext.clone(),
            count: *count,
        })
        .collect();
    top.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| locale_compare(&a.ext, &b.ext)));
    // The fork reports only the five most frequent extensions, but the total includes every entry.
    top.truncate(5);
    (Some(total), Some(top))
}
