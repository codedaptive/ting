// codechi:test rit
//! The discovery summary of a cold build (the files discovery skipped as unsupported and the extensions they came
//! with) and the per-file scanning reports discovery makes before any file is parsed. Builds run through the
//! shared project entry, with the database pinned beside the project root rather than inside it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::ThreadId;
use std::time::Duration;

use ::source_files::scan_directory;
use ::source_files::ScanConfig;
use ::store::Store;
use ::index::build_project_index;
use ::index::sync_project_index;
use ::index::IndexOptions;
use ::index::IndexPhase;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ResolutionOutcome;
use ::index::UnsupportedExtensionCount;

use crate::support::{temp_tree, write};

/// Three supported Rust files and four unsupported files: a Markdown note, a manifest, an upper-case text file (its
/// suffix is read in lowercase) and a backup.
fn mixed_tree(root: &Path) {
    write(root, "src/a.rs", "use crate::b::b;\npub fn a() { b(); }\n");
    write(root, "src/b.rs", "pub fn b() {}\n");
    write(root, "src/lib.rs", "mod a;\nmod b;\n");
    write(root, "README.md", "# notes\n");
    write(root, "package.json", "{}\n");
    write(root, "NOTES.TXT", "todo\n");
    write(root, "old.bak", "old\n");
}

/// The mixed tree's summary: four files, one of each extension, in extension order.
fn mixed_top() -> Vec<UnsupportedExtensionCount> {
    vec![entry(".bak", 1), entry(".json", 1), entry(".md", 1), entry(".txt", 1)]
}

fn entry(ext: &str, count: usize) -> UnsupportedExtensionCount {
    UnsupportedExtensionCount { ext: ext.to_string(), count }
}

fn build(root: &Path, db: &Path, options: &IndexOptions<'_>) -> IndexResult {
    build_project_index(root, db, options, Duration::ZERO, &mut |_| {}, None).unwrap()
}

/// Builds the mixed tree on one thread with one file in flight, setting the cancel flag at the first report that
/// `trigger` picks. Returns the result and how many files the store then holds.
fn cancelled_at(name: &str, trigger: fn(&IndexProgress) -> bool) -> (IndexResult, usize) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    mixed_tree(&root);
    let db = tree.root.join("index.db");
    let cancel = AtomicBool::new(false);
    let options = IndexOptions { threads: 1, window: 1, ..IndexOptions::default() };
    let mut raise = |p: &IndexProgress| {
        if trigger(p) {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let result = build_project_index(&root, &db, &options, Duration::ZERO, &mut raise, Some(&cancel)).unwrap();
    let files = Store::open_reader(&db).unwrap().counts().unwrap().files;
    (result, files)
}

#[test]
fn rit_unsupported_summary_reports_accepted_scanning_files_before_parsing() {
    let tree = temp_tree("unsupported-summary-progress");
    let root = tree.root.join("repo");
    mixed_tree(&root);
    let db = tree.root.join("index.db");
    let mut events: Vec<(IndexProgress, ThreadId)> = Vec::new();
    let result = build_project_index(
        &root,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |p: &IndexProgress| events.push((p.clone(), std::thread::current().id())),
        None,
    )
    .unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");

    let caller = std::thread::current().id();
    assert!(events.iter().all(|(_, thread)| *thread == caller), "every report comes from the calling thread");
    assert_eq!(
        events[0].0,
        IndexProgress {
            phase: IndexPhase::Scanning,
            current: 0,
            total: 0,
            current_file: None,
        },
        "the initial scanning report stays"
    );

    let accepted = scan_directory(&root, &ScanConfig::default());
    assert_eq!(accepted.len(), 3, "the three supported files are the accepted ones: {accepted:?}");
    let per_file: Vec<(usize, usize, Option<String>)> = events
        .iter()
        .map(|(p, _)| p)
        .filter(|p| p.phase == IndexPhase::Scanning && p.current > 0)
        .map(|p| (p.current, p.total, p.current_file.clone()))
        .collect();
    let expected: Vec<(usize, usize, Option<String>)> = accepted
        .iter()
        .enumerate()
        .map(|(i, path)| (i + 1, 0, Some(path.clone())))
        .collect();
    assert_eq!(per_file, expected, "one scanning report per accepted file, in discovery order, total unknown");

    let last_scanning = events.iter().rposition(|(p, _)| p.phase == IndexPhase::Scanning);
    let first_parsing = events.iter().position(|(p, _)| p.phase == IndexPhase::Parsing);
    assert!(last_scanning < first_parsing, "every scanning report comes before parsing begins");

    assert_eq!(result.files_discovered, 3);
    assert_eq!(result.files_skipped_unsupported, Some(4), "{result:?}");
    assert_eq!(result.top_unsupported_extensions, Some(mixed_top()));
}

#[test]
fn rit_unsupported_summary_ranks_the_top_five_and_sums_every_extension() {
    let tree = temp_tree("unsupported-summary-rank");
    let root = tree.root.join("repo");
    write(&root, "src/lib.rs", "pub fn lib() {}\n");
    for n in 1..=5 {
        write(&root, &format!("logs/{n}.log"), "x\n");
    }
    write(&root, "docs/a.txt", "x\n");
    write(&root, "docs/b.txt", "x\n");
    write(&root, "docs/c.txt", "x\n");
    write(&root, "docs/NOTES.TXT", "x\n");
    for name in ["x.a_b", "y.a_b", "x.a-b", "y.a-b"] {
        write(&root, &format!("odd/{name}"), "x\n");
    }
    write(&root, "old.bak", "x\n");
    write(&root, "data.csv", "x\n");
    write(&root, "tmp.zz", "x\n");
    let db = tree.root.join("index.db");
    let result = build(&root, &db, &IndexOptions::default());
    assert_eq!(result.files_skipped_unsupported, Some(16), "every extension counts, not only the top five");
    assert_eq!(
        result.top_unsupported_extensions,
        Some(vec![entry(".log", 5), entry(".txt", 4), entry(".a_b", 2), entry(".a-b", 2), entry(".bak", 1)]),
        "by count, then locale order: `_` sorts before `-`, where byte order would put `-` first"
    );
}

#[test]
fn rit_unsupported_summary_leaves_out_excluded_and_ignored_files_and_lowercases_suffixes() {
    let tree = temp_tree("unsupported-summary-config");
    let root = tree.root.join("repo");
    write(&root, ".gitignore", "ignored/\n*.tmp\n");
    write(&root, "src/a.rs", "pub fn a() {}\n");
    write(&root, "ignored/cache.log", "x\n");
    write(&root, "scratch.tmp", "x\n");
    write(&root, "generated/out.log", "x\n");
    write(&root, "VISIBLE.LOG", "x\n");
    write(&root, "Notes.MD", "x\n");
    let db = tree.root.join("index.db");
    let options = IndexOptions {
        scan: Some(ScanConfig { exclude: vec!["generated/".into()], ..ScanConfig::default() }),
        ..IndexOptions::default()
    };
    let result = build(&root, &db, &options);
    assert_eq!(result.files_skipped_unsupported, Some(2), "{result:?}");
    assert_eq!(result.top_unsupported_extensions, Some(vec![entry(".log", 1), entry(".md", 1)]));
}

#[test]
fn rit_unsupported_summary_is_absent_when_discovery_skipped_nothing() {
    let tree = temp_tree("unsupported-summary-none");
    let root = tree.root.join("repo");
    write(&root, "src/a.rs", "pub fn a() {}\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    let db = tree.root.join("index.db");
    let result = build(&root, &db, &IndexOptions::default());
    assert!(result.success, "{result:?}");
    assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
}

#[test]
fn rit_unsupported_summary_reports_a_tree_with_only_unsupported_files() {
    let tree = temp_tree("unsupported-summary-only");
    let root = tree.root.join("repo");
    write(&root, "README.md", "# notes\n");
    write(&root, "data.csv", "a,b\n");
    let db = tree.root.join("index.db");
    let result = build(&root, &db, &IndexOptions::default());
    assert_eq!(result.files_discovered, 0);
    assert_eq!(result.files_skipped_unsupported, Some(2), "{result:?}");
    assert_eq!(result.top_unsupported_extensions, Some(vec![entry(".csv", 1), entry(".md", 1)]));
}

#[test]
fn rit_unsupported_summary_walk_include_adds_a_file_without_a_scanning_report() {
    let tree = temp_tree("unsupported-summary-include");
    let root = tree.root.join("repo");
    write(&root, ".gitignore", "gen/\n");
    write(&root, "src/a.rs", "pub fn a() {}\n");
    write(&root, "gen/b.rs", "pub fn b() {}\n");
    let db = tree.root.join("index.db");
    let options = IndexOptions {
        scan: Some(ScanConfig { include: vec!["gen/".into()], ..ScanConfig::default() }),
        ..IndexOptions::default()
    };
    let mut scanning: Vec<IndexProgress> = Vec::new();
    let result = build_project_index(
        &root,
        &db,
        &options,
        Duration::ZERO,
        &mut |p: &IndexProgress| {
            if p.phase == IndexPhase::Scanning {
                scanning.push(p.clone());
            }
        },
        None,
    )
    .unwrap();
    assert_eq!(result.files_discovered, 2, "{result:?}");
    let reported: Vec<Option<String>> =
        scanning.iter().filter(|p| p.current > 0).map(|p| p.current_file.clone()).collect();
    assert_eq!(reported, vec![Some("src/a.rs".to_string())], "the walk's final include union reports nothing");
    assert!(Store::open_reader(&db).unwrap().file_by_path("gen/b.rs").unwrap().is_some());
}

#[test]
fn rit_unsupported_summary_is_omitted_when_cancelled_before_the_first_file_is_found() {
    let trigger = |p: &IndexProgress| p.phase == IndexPhase::Scanning && p.current == 0;
    let (result, files) = cancelled_at("unsupported-summary-cancel-initial", trigger);
    assert!(result.cancelled && !result.success, "{result:?}");
    assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
    assert_eq!(files, 0, "a cut-short fresh cold build writes no rows (rule 56)");
    assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
    assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
}

#[test]
fn rit_unsupported_summary_is_omitted_when_cancelled_while_scanning() {
    let trigger = |p: &IndexProgress| p.phase == IndexPhase::Scanning && p.current == 1;
    let (result, files) = cancelled_at("unsupported-summary-cancel-scan", trigger);
    assert!(result.cancelled && !result.success, "{result:?}");
    assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
    assert_eq!(files, 0, "a cut-short fresh cold build writes no rows (rule 56)");
    assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
    assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
}

#[test]
fn rit_unsupported_summary_is_kept_when_cancelled_while_parsing() {
    let trigger = |p: &IndexProgress| p.phase == IndexPhase::Parsing;
    let (result, files) = cancelled_at("unsupported-summary-cancel-parse", trigger);
    assert!(result.cancelled && !result.success, "{result:?}");
    assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
    assert_eq!(files, 0, "a cut-short fresh cold build writes no rows (rule 56)");
    assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
    assert_eq!(result.files_skipped_unsupported, Some(4));
    assert_eq!(result.top_unsupported_extensions, Some(mixed_top()));
}

#[test]
fn rit_unsupported_summary_sync_reextraction_reports_no_summary() {
    let tree = temp_tree("unsupported-summary-sync");
    let root = tree.root.join("repo");
    mixed_tree(&root);
    let db = tree.root.join("index.db");
    let built = build(&root, &db, &IndexOptions::default());
    assert_eq!(built.files_skipped_unsupported, Some(4));
    write(&root, "src/b.rs", "pub fn b() { }\n");
    let synced = sync_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(synced.success, "{synced:?}");
    assert_eq!(synced.modified, ["src/b.rs"], "{synced:?}");
    assert_eq!(
        (synced.extraction.files_skipped_unsupported, synced.extraction.top_unsupported_extensions),
        (None, None),
        "a sync's re-extraction does no discovery, so it carries no summary"
    );
}
