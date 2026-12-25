// codechi:test rit
use super::summarize_scan_skips::summarize_scan_skips;
use ::source_files::ScanSkipStats;
use crate::UnsupportedExtensionCount;

fn stats(entries: &[(&str, usize)], code: usize, data: usize) -> ScanSkipStats {
    let mut stats = ScanSkipStats { passed_over_code: code, passed_over_data: data, ..ScanSkipStats::default() };
    stats.unsupported_by_extension.extend(entries.iter().map(|(ext, count)| (ext.to_string(), *count)));
    stats
}

fn entry(ext: &str, count: usize) -> UnsupportedExtensionCount {
    UnsupportedExtensionCount { ext: ext.to_string(), count }
}

#[test]
fn summarize_scan_skips_totals_passed_over_files_and_ranks_the_top_five() {
    let ranked = vec![entry(".zz", 3), entry(".a_b", 2), entry(".a-b", 2), entry(".md", 2), entry(".aa", 1)];
    let named: &[(&str, usize)] =
        &[(".zz", 3), (".aa", 1), (".a_b", 2), (".a-b", 2), (".csv", 1), (".bak", 1), (".md", 2)];
    let rows: Vec<(&str, ScanSkipStats, Option<usize>, Option<Vec<UnsupportedExtensionCount>>)> = vec![
        ("empty tally", ScanSkipStats::default(), None, None),
        ("named files only", stats(named, 5, 7), Some(12), Some(ranked.clone())),
        ("plus two data files with an unreadable extension", stats(named, 5, 9), Some(14), Some(ranked)),
        ("only unreadable-extension data files", stats(&[], 0, 3), Some(3), Some(vec![])),
        (
            "unnamed source files stay out of the total",
            ScanSkipStats { not_indexed_unnamed: 4, ..stats(&[(".csv", 1)], 0, 1) },
            Some(1),
            Some(vec![entry(".csv", 1)]),
        ),
    ];
    for (name, tally, total, top) in rows {
        assert_eq!(summarize_scan_skips(&tally), (total, top), "{name}");
    }
}
