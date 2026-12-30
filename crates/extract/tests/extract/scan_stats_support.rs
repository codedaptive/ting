//! Throwaway trees and scans for the scan statistics and progress tests: one file list built as a git repo or as a
//! plain folder, and a scan that attaches both optional arguments so each test sees what the scan reported.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

use ::source_files::scan_directory_with_options;
use ::source_files::ScanConfig;
use ::source_files::ScanSkipStats;

static NEXT: AtomicUsize = AtomicUsize::new(0);
static GIT_ENV: Once = Once::new();

/// What one scan returned, and what it reported through each optional argument.
pub struct Scan {
    pub files: Vec<String>,
    pub stats: ScanSkipStats,
    pub events: Vec<(usize, String)>,
}

/// A temp folder removed on drop.
pub struct Tree {
    pub root: PathBuf,
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A fresh empty folder. Also points git at an empty global config, once per process, so the machine's own excludes
/// cannot change what a test sees.
pub fn tree(name: &str) -> Tree {
    GIT_ENV.call_once(|| {
        // The null device needs no temp-file owner and stays usable when overlapping fixtures drop.
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!("ting-scan-stats-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    // Canonical, since git prints canonical paths and macOS temp folders sit behind a symlink.
    Tree { root: fs::canonicalize(&root).unwrap() }
}

/// Writes each `(path, body)` under `root`, creating its folders.
pub fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (rel, body) in files {
        write_bytes(root, rel, body.as_bytes());
    }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write_bytes(root: &Path, rel: &str, body: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// `git init` in `root`, then `git add -A` when `stage_all`: staged files are tracked, the rest untracked.
pub fn git_init(root: &Path, stage_all: bool) {
    git(root, &["init", "-q"]);
    if stage_all {
        git(root, &["add", "-A"]);
    }
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} in {}", root.display());
}

/// A git repo holding `files`, all staged or none.
pub fn git_tree(name: &str, files: &[(&str, &str)], stage_all: bool) -> Tree {
    let t = tree(name);
    write_files(&t.root, files);
    git_init(&t.root, stage_all);
    t
}

/// A plain folder holding `files`, outside any repo.
pub fn plain_tree(name: &str, files: &[(&str, &str)]) -> Tree {
    let t = tree(name);
    write_files(&t.root, files);
    t
}

/// Scans `root` with `stats` as the caller's map and a recorder for progress, both attached, and checks that the
/// passed-over code and data counts sum to the extension map's and that every ignored path counts as data.
pub fn scan_with(root: &Path, config: &ScanConfig, mut stats: ScanSkipStats) -> Scan {
    let passed_before = stats.passed_over_code + stats.passed_over_data;
    let map_before: usize = stats.unsupported_by_extension.values().sum();
    let ignored_before = stats.ignored_data;
    let paths_before = stats.ignored_paths;
    let mut events = Vec::new();
    let mut record = |count: usize, path: &str| events.push((count, path.to_string()));
    let files = scan_directory_with_options(root, config, Some(&mut record), Some(&mut stats));
    assert_eq!(stats.passed_over_code + stats.passed_over_data - passed_before,
        stats.unsupported_by_extension.values().sum::<usize>() - map_before);
    assert_eq!(stats.ignored_data - ignored_before, stats.ignored_paths - paths_before);
    Scan { files, stats, events }
}

/// `scan_with` on an empty map.
pub fn scan(root: &Path, config: &ScanConfig) -> Scan {
    scan_with(root, config, ScanSkipStats::default())
}

/// The same tree scanned on both paths: `build` lays it out in a git repo with nothing staged (every file untracked)
/// and in a plain folder. Returns the git scan, then the plain one.
pub fn scan_both_built(name: &str, build: impl Fn(&Path), config: &ScanConfig) -> (Scan, Scan) {
    let git = tree(&format!("{name}-git"));
    let plain = tree(&format!("{name}-plain"));
    build(git.root.as_path());
    build(plain.root.as_path());
    git_init(&git.root, false);
    (scan(&git.root, config), scan(&plain.root, config))
}

/// `scan_both_built` for files given as `(path, body)`.
pub fn scan_both(name: &str, files: &[(&str, &str)], config: &ScanConfig) -> (Scan, Scan) {
    scan_both_built(name, |root| write_files(root, files), config)
}

/// The counts a scan's map should hold, as `(extension, count)` pairs.
pub fn tally(pairs: &[(&str, usize)]) -> HashMap<String, usize> {
    pairs.iter().map(|(ext, count)| (ext.to_string(), *count)).collect()
}

/// The paths sorted, for comparisons where the order is not the point.
pub fn sorted(files: &[String]) -> Vec<String> {
    let mut sorted = files.to_vec();
    sorted.sort();
    sorted
}

/// Every accepted file was reported once, with the running count, in the order the scan returned it.
pub fn assert_progress_matches(scan: &Scan) {
    let expected: Vec<(usize, String)> =
        scan.files.iter().enumerate().map(|(i, file)| (i + 1, file.clone())).collect();
    assert_eq!(scan.events, expected);
}
