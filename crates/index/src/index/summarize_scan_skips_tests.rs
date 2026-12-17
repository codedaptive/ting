// codechi:test rit
use super::summarize_scan_skips::summarize_scan_skips;
use ::source_files::ScanSkipStats;
use crate::UnsupportedExtensionCount;

fn stats(entries: &[(&str, usize)]) -> ScanSkipStats {
    let mut stats = ScanSkipStats::default();
    stats.unsupported_by_extension.extend(entries.iter().map(|(ext, count)| (ext.to_string(), *count)));
    stats
}

fn entry(ext: &str, count: usize) -> UnsupportedExtensionCount {
    UnsupportedExtensionCount { ext: ext.to_string(), count }
}

#[test]
fn unsupported_summary_an_empty_tally_has_no_summary() {
    assert_eq!(summarize_scan_skips(&ScanSkipStats::default()), (None, None));
}

#[test]
fn unsupported_summary_sums_every_extension_and_ranks_the_top_five() {
    let tally = stats(&[(".zz", 3), (".aa", 1), (".a_b", 2), (".a-b", 2), (".csv", 1), (".bak", 1), (".md", 2)]);
    let (total, top) = summarize_scan_skips(&tally);
    assert_eq!(total, Some(12));
    assert_eq!(
        top,
        Some(vec![entry(".zz", 3), entry(".a_b", 2), entry(".a-b", 2), entry(".md", 2), entry(".aa", 1)]),
        "count first, then locale order: `.zz` leads on count alone; `.aa` beats `.bak` and `.csv` on locale"
    );
}
