// codechi:test zit
//! `kit_wal_bytes`: the WAL's length from the Kit's frame count and page size, a 32-byte header plus `page_size + 24`
//! bytes per frame; zero when the Kit reports no frames or either value is missing.

use persistence_kit::StorageStats;

use super::kit_wal_bytes::kit_wal_bytes;

/// SQLite-shaped stats with only the two values `kit_wal_bytes` reads chosen by the test.
fn stats(page_size: Option<i32>, wal_frame_count: Option<i32>) -> StorageStats {
    StorageStats {
        logical_size_bytes: 4096,
        page_size,
        page_count: Some(1),
        freelist_page_count: Some(0),
        wal_frame_count,
        cache_hit_ratio: None,
        transaction_commit_count: None,
        transaction_rollback_count: None,
        deadlock_count: None,
        lock_contention: Some(false),
        row_count: None,
        blob_count: None,
        captured_at_secs: 0,
    }
}

#[test]
fn no_frames_is_zero() {
    assert_eq!(kit_wal_bytes(&stats(Some(4096), Some(0))), 0);
}

#[test]
fn a_missing_page_size_is_zero() {
    assert_eq!(kit_wal_bytes(&stats(None, Some(3))), 0);
}

#[test]
fn a_missing_frame_count_is_zero() {
    assert_eq!(kit_wal_bytes(&stats(Some(4096), None)), 0);
}

#[test]
fn is_the_header_plus_whole_frames() {
    assert_eq!(kit_wal_bytes(&stats(Some(4096), Some(3))), 32 + 3 * 4120);
}

#[test]
fn a_wrapped_frame_count_is_read_back_unsigned() {
    // The Kit stores the frame count `as i32`, keeping the low 32 bits: 2^32 - 1 frames arrive as -1.
    assert_eq!(
        kit_wal_bytes(&stats(Some(4096), Some(-1))),
        32 + 4_294_967_295_u64 * (4096 + 24)
    );
}

mod integration {
    use persistence_kit::StorageIntrospection;

    use super::super::kit_wal_bytes::kit_wal_bytes;
    use super::super::test_wal::{holder, wal_len, MIB};
    use crate::database::base::kit_storage::kit_storage;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_matches_the_wal_file_on_disk() {
        let dir = TestDir::new("kit-wal-bytes-disk");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 4);
        let storage = kit_storage(&path, 2.0).unwrap();
        let expected = wal_len(&path);
        assert!(expected >= MIB / 4);
        assert_eq!(kit_wal_bytes(&storage.stats(0).unwrap()), expected);
    }
}
