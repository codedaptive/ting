// codechi:test rit
use std::path::Path;

use super::classify_path::classify_path;
use super::engine_test_support::{put, set_mtime};
use ::repo_state::engine::path_change::PathChange;
use ::source_files::{hash_content, stat_of, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::git::temp_dir;

/// The stat of `root`/`rel` as the pre-filter takes it.
fn stat(root: &Path, rel: &str) -> SourceStat {
    let metadata = std::fs::metadata(root.join(rel)).unwrap();
    stat_of(&metadata, metadata.len())
}

#[test]
fn rit_each_verdict_from_disk_and_the_record() {
    let root = temp_dir("classify-path");
    put(&root, "same.rs", "fn same() {}\n");
    put(&root, "edited.rs", "fn edited() {}\n");
    put(&root, "new.rs", "fn new() {}\n");
    std::fs::create_dir_all(root.join("folder.rs")).unwrap();
    let same = hash_content("fn same() {}\n");
    let old = hash_content("fn before() {}\n");
    let classify = |path, hash: Option<&str>, in_scope| classify_path(&root, path, hash, None, false, in_scope);
    assert_eq!(classify("same.rs", Some(&same), true), PathChange::Unchanged);
    assert_eq!(classify("edited.rs", Some(&old), true), PathChange::Modified);
    assert_eq!(classify("new.rs", None, true), PathChange::Added);
    assert_eq!(classify("missing.rs", Some(&old), true), PathChange::Removed);
    assert_eq!(classify("missing.rs", None, true), PathChange::Absent);
    assert_eq!(classify("same.rs", Some(&same), false), PathChange::Removed, "excluded now");
    assert_eq!(classify("new.rs", None, false), PathChange::Absent);
    assert!(matches!(classify("folder.rs", Some(&old), true), PathChange::Unreadable(_)));
}

#[test]
fn rit_a_tracked_file_whose_size_and_mtime_match_is_unchanged_without_reading() {
    let root = temp_dir("classify-path-prefilter");
    put(&root, "a.rs", "fn a() {}\n");
    let recorded = stat(&root, "a.rs");
    let verdict = classify_path(&root, "a.rs", Some("not-the-content-hash"), Some(recorded), false, true);
    assert_eq!(verdict, PathChange::Unchanged, "a read would have found the hash differs");
}

#[test]
fn rit_a_stat_that_differs_is_read_and_hashed() {
    let root = temp_dir("classify-path-stat-differs");
    put(&root, "a.rs", "fn a() {}\n");
    let on_disk = stat(&root, "a.rs");
    let older = SourceStat { modified_at: on_disk.modified_at - 1_000, ..on_disk };
    let bigger = SourceStat { size: on_disk.size + 1, ..on_disk };
    assert_eq!(classify_path(&root, "a.rs", Some("not-the-content-hash"), Some(older), false, true), PathChange::Modified);
    assert_eq!(classify_path(&root, "a.rs", Some("not-the-content-hash"), Some(bigger), false, true), PathChange::Modified);
}

#[test]
fn rit_same_bytes_under_another_stat_is_a_restat_carrying_the_stat_read() {
    let root = temp_dir("classify-path-restat");
    put(&root, "a.rs", "fn a() {}\n");
    let hash = hash_content("fn a() {}\n");
    let on_disk = stat(&root, "a.rs");
    let older = SourceStat { modified_at: on_disk.modified_at - 1_000, ..on_disk };
    assert_eq!(classify_path(&root, "a.rs", Some(&hash), Some(older), false, true), PathChange::Restat(on_disk));
}

#[test]
fn rit_an_oversize_file_whose_stat_matches_is_skipped() {
    let root = temp_dir("classify-path-oversize");
    let file = std::fs::File::create(root.join("big.rs")).unwrap();
    file.set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
    let recorded = stat(&root, "big.rs");
    let verdict = classify_path(&root, "big.rs", Some("not-the-content-hash"), Some(recorded), false, true);
    assert_eq!(verdict, PathChange::Unchanged);
}

#[test]
fn rit_a_recorded_mtime_of_zero_is_never_trusted() {
    let root = temp_dir("classify-path-zero-mtime");
    put(&root, "a.rs", "fn a() {}\n");
    set_mtime(&root, "a.rs", 0);
    let recorded = stat(&root, "a.rs");
    assert_eq!(recorded.modified_at, 0, "the file's own mtime is the epoch, so the stats are equal");
    let verdict = classify_path(&root, "a.rs", Some("not-the-content-hash"), Some(recorded), false, true);
    assert_eq!(verdict, PathChange::Modified);
}

#[test]
fn rit_out_of_scope_missing_and_folder_paths_keep_their_verdicts_with_a_matching_stat() {
    let root = temp_dir("classify-path-stat-gates");
    put(&root, "a.rs", "fn a() {}\n");
    std::fs::create_dir_all(root.join("folder.rs")).unwrap();
    let recorded = stat(&root, "a.rs");
    let folder = stat(&root, "folder.rs");
    let hash = hash_content("fn a() {}\n");
    assert_eq!(classify_path(&root, "a.rs", Some(&hash), Some(recorded), false, false), PathChange::Removed);
    assert_eq!(classify_path(&root, "missing.rs", Some(&hash), Some(recorded), false, true), PathChange::Removed);
    assert!(matches!(classify_path(&root, "folder.rs", Some(&hash), Some(folder), false, true), PathChange::Unreadable(_)));
}
