//! Builder lifecycle and the content counter in server rule 56 and ADR 0105.
use persistence_kit::{SchemaDeclaration, Storage};
use search_sidecar::{base_path, delta_path, search_sidecar_path, sidecar_storage, SEARCH_KIT_ID};
use search_sink_api::SearchSink;
use search_writer::SearchWriter;
use shared::test_support::TempDir;
use store_location::DATABASE_FILENAME;

#[test]
fn only_writes_create_the_sidecar_and_only_commit_creates_the_delta() {
    let dir = TempDir::new("lazy-writer");
    let db = dir.join(DATABASE_FILENAME);
    let path = search_sidecar_path(&db);
    let mut w = SearchWriter::open(&db).unwrap();
    assert_eq!(w.stamped().unwrap(), None);
    assert!(!w.needs_compact().unwrap());
    assert!(!path.exists());
    w.rebuild(&[]).unwrap();
    w.begin().unwrap();
    assert!(path.exists());
    assert!(!delta_path(&path).exists());
    w.commit().unwrap();
    assert!(delta_path(&path).exists());
}

#[test]
fn a_future_format_is_refused_even_if_it_appeared_after_open() {
    let dir = TempDir::new("newer-format");
    let db = dir.join(DATABASE_FILENAME);
    let mut w = SearchWriter::open(&db).unwrap();
    let storage = sidecar_storage(&search_sidecar_path(&db), 1.0).unwrap();
    storage
        .open(&SchemaDeclaration::new(SEARCH_KIT_ID, 99, vec![]))
        .unwrap();
    drop(storage);
    assert!(SearchWriter::open(&db).is_err());
    assert!(w.stamped().is_err());
    assert!(w.begin().is_err());
}

#[test]
fn a_content_stamp_is_committed_with_the_batch_and_plain_stamps_clear_its_basis() {
    let dir = TempDir::new("stamp-basis");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    let w: &mut dyn SearchSink = &mut writer;
    assert!(w.keeps_stamp());
    w.rebuild(&[]).unwrap();
    w.stamp_content_revision(5).unwrap();
    w.begin().unwrap();
    w.stamp_content_revision(7).unwrap();
    assert_eq!(w.stamped_content_revision().unwrap(), Some(5));
    w.commit().unwrap();
    let mut reopened = SearchWriter::open(&db).unwrap();
    assert_eq!(reopened.stamped_content_revision().unwrap(), Some(7));
    w.stamp(8).unwrap();
    assert_eq!(w.stamped().unwrap(), Some(8));
    assert_eq!(w.stamped_content_revision().unwrap(), None);
}

#[test]
fn invalid_stamps_never_create_or_overwrite_a_revision() {
    let dir = TempDir::new("stamp-refused");
    let mut w = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    assert!(w.stamp_content_revision(1).is_err());
    assert!(w.stamp(1).is_err());
    assert_eq!(w.stamped().unwrap(), None);
    w.rebuild(&[]).unwrap();
    w.stamp_content_revision(7).unwrap();
    assert!(w.stamp(u64::MAX).is_err());
    w.begin().unwrap();
    assert!(w.stamp_content_revision(u64::MAX).is_err());
    w.commit().unwrap();
    assert_eq!(w.stamped_content_revision().unwrap(), Some(7));
}

#[test]
fn begin_abandons_pending_stamps_but_compact_preserves_an_open_batch() {
    let dir = TempDir::new("abandon");
    let mut w = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    w.begin().unwrap();
    w.stamp(7).unwrap();
    w.begin().unwrap();
    w.commit().unwrap();
    assert_eq!(w.stamped().unwrap(), None);
    w.begin().unwrap();
    w.stamp_content_revision(9).unwrap();
    assert!(w.compact(&[]).is_err());
    w.commit().unwrap();
    assert_eq!(w.stamped_content_revision().unwrap(), Some(9));
    w.begin().unwrap();
    w.rebuild(&[]).unwrap();
    assert!(w.commit().is_err());
    assert_eq!(w.stamped().unwrap(), None);
}

#[test]
fn a_concurrent_commit_rejects_and_ends_the_stale_batch() {
    let dir = TempDir::new("writer-race");
    let db = dir.join(DATABASE_FILENAME);
    let mut w = SearchWriter::open(&db).unwrap();
    w.begin().unwrap();
    w.stamp(1).unwrap();
    let mut other = SearchWriter::open(&db).unwrap();
    other.begin().unwrap();
    other.stamp(2).unwrap();
    other.commit().unwrap();
    assert!(w.commit().is_err());
    assert_eq!(w.stamped().unwrap(), Some(2));
    assert!(w.remove_file("a").is_err());
    assert!(w.replace_file("a", &[]).is_err());
    assert!(w.commit().is_err());
}

#[test]
fn discard_removes_the_tiers_and_allows_a_fresh_start() {
    let dir = TempDir::new("discard");
    let db = dir.join(DATABASE_FILENAME);
    let path = search_sidecar_path(&db);
    let mut w = SearchWriter::open(&db).unwrap();
    w.rebuild(&[]).unwrap();
    w.begin().unwrap();
    w.commit().unwrap();
    w.begin().unwrap();
    w.discard(&db).unwrap();
    assert!(!path.exists() && !delta_path(&path).exists() && !base_path(&path, 1).exists());
    assert!(w.commit().is_err());
    w.rebuild(&[]).unwrap();
    assert!(base_path(&path, 1).exists());
}
