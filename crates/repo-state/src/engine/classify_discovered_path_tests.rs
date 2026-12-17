// codechi:test rit
use super::classify_discovered_path::classify_discovered_path;
use ::index::engine::engine_test_support::put;
use super::path_change::PathChange;
use ::source_files::hash_content;
use ::source_files::oversize_stamp;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use ::source_files::MPEG_TS_SNIFF_BYTES;
use crate::git::temp_dir;

#[test]
fn rit_discovered_text_is_compared_by_content_hash() {
    let root = temp_dir("classify-discovered-text");
    put(&root, "same.rs", "fn same() {}\n");
    put(&root, "edited.rs", "fn edited() {}\n");
    put(&root, "new.rs", "fn new() {}\n");
    assert_eq!(
        classify_discovered_path(&root, "same.rs", Some(&hash_content("fn same() {}\n")), true),
        PathChange::Unchanged
    );
    assert_eq!(
        classify_discovered_path(&root, "edited.rs", Some(&hash_content("fn before() {}\n")), true),
        PathChange::Modified
    );
    assert_eq!(classify_discovered_path(&root, "new.rs", None, true), PathChange::Added);
}

#[test]
fn zut_discovery_absence_removes_tracked_and_leaves_untracked_absent() {
    let root = temp_dir("classify-discovery-absent");
    put(&root, "excluded.rs", "fn excluded() {}\n");
    std::fs::create_dir_all(root.join("directory.rs")).unwrap();
    for path in ["missing.rs", "directory.rs", "excluded.rs"] {
        assert_eq!(classify_discovered_path(&root, path, Some("old"), false), PathChange::Removed);
        assert_eq!(classify_discovered_path(&root, path, None, false), PathChange::Absent);
    }
}

#[test]
fn rit_discovered_missing_tracked_path_is_removed() {
    let root = temp_dir("classify-discovered-missing-tracked");
    assert_eq!(classify_discovered_path(&root, "missing.rs", Some("old"), true), PathChange::Removed);
}

#[test]
fn rit_discovered_missing_untracked_path_is_absent() {
    let root = temp_dir("classify-discovered-missing-untracked");
    assert_eq!(classify_discovered_path(&root, "missing.rs", None, true), PathChange::Absent);
}

#[test]
fn rit_discovered_directory_is_unreadable_whether_tracked_or_not() {
    let root = temp_dir("classify-discovered-directory");
    std::fs::create_dir_all(root.join("directory.rs")).unwrap();
    assert!(matches!(classify_discovered_path(&root, "directory.rs", Some("old"), true), PathChange::Unreadable(_)));
    assert!(matches!(classify_discovered_path(&root, "directory.rs", None, true), PathChange::Unreadable(_)));
}

#[test]
fn rit_a_discovered_transport_stream_is_removed_when_tracked_and_absent_otherwise() {
    let root = temp_dir("classify-discovered-video");
    let mut bytes = vec![0; MPEG_TS_SNIFF_BYTES];
    for packet in bytes.chunks_mut(188) {
        packet[0] = 0x47;
    }
    std::fs::write(root.join("clip.ts"), bytes).unwrap();
    assert_eq!(classify_discovered_path(&root, "clip.ts", Some("old"), true), PathChange::Removed);
    assert_eq!(classify_discovered_path(&root, "clip.ts", None, true), PathChange::Absent);
}

#[test]
fn rit_oversize_content_uses_the_indexed_size_stamp() {
    let root = temp_dir("classify-discovered-oversize");
    std::fs::File::create(root.join("large.rs")).unwrap().set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
    let stamp = hash_content(&oversize_stamp(MAX_SOURCE_FILE_SIZE_BYTES + 1));
    assert_eq!(classify_discovered_path(&root, "large.rs", Some(&stamp), true), PathChange::Unchanged);
    assert_eq!(classify_discovered_path(&root, "large.rs", Some("old"), true), PathChange::Modified);
    assert_eq!(classify_discovered_path(&root, "large.rs", None, true), PathChange::Added);
}
