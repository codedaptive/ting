// codechi:test rit
use std::path::Path;

use super::classify_path::classify_path;
use super::engine_test_support::{put, set_mtime};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::source_files::DiskFileSource;
use ::repo_state::engine::path_change::PathChange;
use ::source_files::{hash_content, stat_of, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::git::temp_dir;

fn stat(root: &Path, rel: &str) -> SourceStat {
    let metadata = std::fs::metadata(root.join(rel)).unwrap();
    stat_of(&metadata, metadata.len())
}

fn settled(stat: SourceStat) -> Option<(SourceStat, i64)> {
    Some((stat, stat.modified_at + 5_000))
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
    let classify = |path, hash: Option<&str>, in_scope| classify_path(&DiskFileSource, &root, path, hash, None, false, in_scope);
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
    let recorded = settled(stat(&root, "a.rs"));
    let verdict = classify_path(&DiskFileSource, &root, "a.rs", Some("not-the-content-hash"), recorded, false, true);
    assert_eq!(verdict, PathChange::Unchanged, "a read would have found the hash differs");
}

#[test]
fn rit_a_matching_stat_recorded_in_the_same_tick_as_the_write_is_read_and_hashed() {
    let root = temp_dir("classify-path-racy");
    put(&root, "a.rs", "fn a() {}\n");
    let on_disk = stat(&root, "a.rs");
    for (label, indexed_at, expected) in [
        ("same ms", on_disk.modified_at, PathChange::Modified),
        ("999 ms after", on_disk.modified_at + 999, PathChange::Modified),
        ("1000 ms after", on_disk.modified_at + 1_000, PathChange::Unchanged),
    ] {
        let verdict = classify_path(&DiskFileSource, &root, "a.rs", Some("not-the-content-hash"), Some((on_disk, indexed_at)), false, true);
        assert_eq!(verdict, expected, "{label}");
    }
}

#[test]
fn rit_a_stat_that_differs_is_read_and_hashed() {
    let root = temp_dir("classify-path-stat-differs");
    put(&root, "a.rs", "fn a() {}\n");
    let on_disk = stat(&root, "a.rs");
    let older = SourceStat { modified_at: on_disk.modified_at - 1_000, ..on_disk };
    let bigger = SourceStat { size: on_disk.size + 1, ..on_disk };
    assert_eq!(classify_path(&DiskFileSource, &root, "a.rs", Some("not-the-content-hash"), settled(older), false, true), PathChange::Modified);
    assert_eq!(classify_path(&DiskFileSource, &root, "a.rs", Some("not-the-content-hash"), settled(bigger), false, true), PathChange::Modified);
}

#[test]
fn rit_same_bytes_under_another_stat_is_a_restat_carrying_the_stat_read() {
    let root = temp_dir("classify-path-restat");
    put(&root, "a.rs", "fn a() {}\n");
    let hash = hash_content("fn a() {}\n");
    let on_disk = stat(&root, "a.rs");
    let older = SourceStat { modified_at: on_disk.modified_at - 1_000, ..on_disk };
    assert_eq!(classify_path(&DiskFileSource, &root, "a.rs", Some(&hash), settled(older), false, true), PathChange::Restat(on_disk));
}

#[test]
fn rit_an_oversize_file_whose_stat_matches_is_skipped() {
    let root = temp_dir("classify-path-oversize");
    let file = std::fs::File::create(root.join("big.rs")).unwrap();
    file.set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
    let recorded = settled(stat(&root, "big.rs"));
    let verdict = classify_path(&DiskFileSource, &root, "big.rs", Some("not-the-content-hash"), recorded, false, true);
    assert_eq!(verdict, PathChange::Unchanged);
}

#[test]
fn rit_a_recorded_mtime_of_zero_is_never_trusted() {
    let root = temp_dir("classify-path-zero-mtime");
    put(&root, "a.rs", "fn a() {}\n");
    set_mtime(&root, "a.rs", 0);
    let recorded = stat(&root, "a.rs");
    assert_eq!(recorded.modified_at, 0, "the file's own mtime is the epoch, so the stats are equal");
    let verdict = classify_path(&DiskFileSource, &root, "a.rs", Some("not-the-content-hash"), settled(recorded), false, true);
    assert_eq!(verdict, PathChange::Modified);
}

#[test]
fn rit_out_of_scope_missing_and_folder_paths_keep_their_verdicts_with_a_matching_stat() {
    let root = temp_dir("classify-path-stat-gates");
    put(&root, "a.rs", "fn a() {}\n");
    std::fs::create_dir_all(root.join("folder.rs")).unwrap();
    let recorded = settled(stat(&root, "a.rs"));
    let folder = settled(stat(&root, "folder.rs"));
    let hash = hash_content("fn a() {}\n");
    assert_eq!(classify_path(&DiskFileSource, &root, "a.rs", Some(&hash), recorded, false, false), PathChange::Removed);
    assert_eq!(classify_path(&DiskFileSource, &root, "missing.rs", Some(&hash), recorded, false, true), PathChange::Removed);
    assert!(matches!(classify_path(&DiskFileSource, &root, "folder.rs", Some(&hash), folder, false, true), PathChange::Unreadable(_)));
}

#[test]
fn zut_classifies_paths_from_the_supplied_source() {
    let root = Path::new("/classify-source");
    let fixture = FileSourceFixture {
        files: vec![("outside/a.rs".into(), b"fn head() {}\n".to_vec())],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    for (path, hash, expected) in [
        ("outside/a.rs", None, PathChange::Added),
        ("outside/a.rs", Some("parent-hash"), PathChange::Modified),
        ("outside/gone.rs", Some("parent-hash"), PathChange::Removed),
    ] {
        assert_eq!(classify_path(&files, root, path, hash, None, false, true), expected, "{path} {hash:?}");
    }
}
