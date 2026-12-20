// codechi:test rit
use super::summarize_scan_skips::summarize_scan_skips;
use ::source_files::ScanSkipStats;

#[test]
fn unsupported_summary_an_empty_tally_has_no_summary() {
    assert_eq!(summarize_scan_skips(&ScanSkipStats::default()), (None, None));
}
