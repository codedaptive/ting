// codechi:test rit
use super::index_test_support::write;
use super::scan_index_paths::scan_index_paths;
use super::{IndexPhase, IndexProgress};
use ::source_files::scan_directory;
use ::source_files::ScanConfig;
use ::source_files::ScanSkipStats;
use ::repo_state::git::temp_dir;

#[test]
fn rit_unsupported_summary_scan_reports_each_accepted_file_as_it_is_found() {
    let dir = temp_dir("unsupported-summary-scan-paths");
    let root = dir.join("project");
    write(&root, "src/a.rs", "pub fn a() {}\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    write(&root, "notes.md", "# notes\n");
    let mut reports: Vec<IndexProgress> = Vec::new();
    let mut stats = ScanSkipStats::default();
    let paths = scan_index_paths(
        &root,
        &ScanConfig::default(),
        &mut |p: &IndexProgress| reports.push(p.clone()),
        &mut stats,
    );
    assert_eq!(paths, scan_directory(&root, &ScanConfig::default()), "the listing as discovery returns it, unsorted");
    assert_eq!(
        reports.first(),
        Some(&IndexProgress { phase: IndexPhase::Scanning, current: 0, total: 0, current_file: None })
    );
    let accepted: Vec<(usize, usize, Option<String>)> =
        reports.iter().skip(1).map(|p| (p.current, p.total, p.current_file.clone())).collect();
    let expected: Vec<(usize, usize, Option<String>)> =
        paths.iter().enumerate().map(|(i, path)| (i + 1, 0, Some(path.clone()))).collect();
    assert_eq!(accepted, expected);
    assert_eq!(stats.unsupported_by_extension.get(".md"), Some(&1));
}
