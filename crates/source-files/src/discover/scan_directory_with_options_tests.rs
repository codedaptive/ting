// codechi:test zit
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::scan_directory;
use crate::discover::scan_directory_with_options;
use crate::discover::ScanConfig;
use crate::discover::ScanSkipStats;
use ::shared::sensitive_path::strip_win32_namespace_prefix;

#[cfg(test)]
mod integration {
    use super::*;

    fn fresh(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("tessera-scan-opts-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        strip_win32_namespace_prefix(&fs::canonicalize(&root).unwrap())
    }

    fn write(root: &Path, rel: &str) {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }

    fn scan_recording(root: &Path, stats: Option<&mut ScanSkipStats>) -> (Vec<String>, Vec<(usize, String)>) {
        let mut events = Vec::new();
        let mut record = |count: usize, path: &str| events.push((count, path.to_string()));
        let files = scan_directory_with_options(root, &ScanConfig::default(), Some(&mut record), stats);
        (files, events)
    }

    fn assert_progress_matches(files: &[String], events: &[(usize, String)]) {
        let expected: Vec<(usize, String)> = files.iter().enumerate().map(|(i, file)| (i + 1, file.clone())).collect();
        assert_eq!(events, expected.as_slice());
    }

    fn tally(pairs: &[(&str, usize)]) -> HashMap<String, usize> {
        pairs.iter().map(|(ext, count)| (ext.to_string(), *count)).collect()
    }

    #[test]
    fn git_listing_reports_each_accepted_file_in_result_order_with_a_running_count() {
        let root = fresh("git-progress");
        for rel in ["src/app.ts", "lib/util.py", "a.move", "docs/guide.md"] {
            write(&root, rel);
        }
        shared::test_repo::git(&root, &["init", "-q"]);
        let (files, events) = scan_recording(&root, None);
        let mut sorted = files.clone();
        sorted.sort();
        assert_eq!(sorted, ["lib/util.py", "src/app.ts"]);
        assert_progress_matches(&files, &events);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn walk_reports_each_accepted_file_in_result_order_with_a_running_count() {
        let root = fresh("walk-progress");
        for rel in ["deep/er/nested/mod.rs", "a.ts", "b.move"] {
            write(&root, rel);
        }
        let (files, events) = scan_recording(&root, None);
        assert_progress_matches(&files, &events);
        assert!(events.iter().any(|(_, path)| path == "deep/er/nested/mod.rs"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn tallies_rejected_files_on_the_git_path_and_on_the_walk() {
        let git = fresh("tally-git");
        let plain = fresh("tally-plain");
        for root in [&git, &plain] {
            for rel in ["a.move", "b.move", "c.pl"] {
                write(root, rel);
            }
        }
        shared::test_repo::git(&git, &["init", "-q"]);
        for root in [&git, &plain] {
            let mut stats = ScanSkipStats::default();
            scan_directory_with_options(root, &ScanConfig::default(), None, Some(&mut stats));
            assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 2), (".pl", 1)]));
            assert_eq!(stats.passed_over_code, 3);
            assert_eq!(stats.passed_over_data, 0);
        }
        fs::remove_dir_all(&git).unwrap();
        fs::remove_dir_all(&plain).unwrap();
    }

    #[test]
    fn adds_to_prepopulated_counts_and_keeps_them_across_scans() {
        let root = fresh("accumulate");
        write(&root, "a.move");
        write(&root, "a.ts");
        let mut stats = ScanSkipStats::default();
        stats.unsupported_by_extension = tally(&[(".move", 5), (".zig", 1)]);
        scan_directory_with_options(&root, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 6), (".zig", 1)]));
        scan_directory_with_options(&root, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 7), (".zig", 1)]));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn without_optional_arguments_it_returns_the_same_paths_as_scan_directory() {
        let root = fresh("compat");
        for rel in ["src/app.ts", "lib/util.py", "a.move", "node_modules/x.ts"] {
            write(&root, rel);
        }
        let mut plain = scan_directory(&root, &ScanConfig::default());
        let mut optional = scan_directory_with_options(&root, &ScanConfig::default(), None, None);
        plain.sort();
        optional.sort();
        assert_eq!(optional, plain);
        assert_eq!(optional, ["lib/util.py", "src/app.ts"]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_missing_root_returns_nothing_and_leaves_the_caller_counts_alone() {
        let root = std::env::temp_dir().join(format!("tessera-scan-opts-{}-missing", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let mut stats = ScanSkipStats::default();
        stats.unsupported_by_extension = tally(&[(".move", 3)]);
        let (files, events) = scan_recording(&root, Some(&mut stats));
        assert!(files.is_empty());
        assert!(events.is_empty());
        assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 3)]));
    }
}
