use super::UnsupportedExtensionCount;
use ::source_files::ScanSkipStats;
use ::shared::locale_compare;

pub(super) fn summarize_scan_skips(
    stats: &ScanSkipStats,
) -> (Option<usize>, Option<Vec<UnsupportedExtensionCount>>) {
    let total = stats.passed_over_code + stats.passed_over_data;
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
    top.truncate(5);
    (Some(total), Some(top))
}
