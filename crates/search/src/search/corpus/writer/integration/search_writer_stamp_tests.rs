// codechi:test rit
use persistence_kit::Storage;

use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::format_one_sidecar;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_storage::sidecar_storage;

fn rebuilt(label: &str) -> (TempDir, SearchWriter) {
    let dir = TempDir::new(label);
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    (dir, writer)
}

#[test]
fn outside_a_batch_the_stamp_is_written_at_once_and_moves_no_generation() {
    let (_dir, mut writer) = rebuilt("stamp-outside");
    let before = meta_of(&writer.sidecar).unwrap();
    writer.stamp(42).unwrap();
    let after = meta_of(&writer.sidecar).unwrap();
    assert_eq!(after.store_revision, Some(42));
    assert_eq!(
        (
            after.base_generation,
            after.delta_generation,
            after.documents
        ),
        (
            before.base_generation,
            before.delta_generation,
            before.documents
        )
    );
}

#[test]
fn a_stamp_after_a_content_revision_stamp_clears_the_marker() {
    let (_dir, mut writer) = rebuilt("stamp-clears-marker");
    writer.stamp_content_revision(41).unwrap();
    writer.stamp(42).unwrap();
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!((meta.store_revision, meta.content_basis), (Some(42), false));
    assert_eq!(writer.stamped().unwrap(), Some(42));
    assert_eq!(writer.stamped_content_revision().unwrap(), None);
}

#[test]
fn inside_a_batch_the_stamp_is_written_by_commit_and_dropped_with_the_batch() {
    let (_dir, mut writer) = rebuilt("stamp-batch");
    writer.stamp(1).unwrap();
    writer.begin().unwrap();
    writer.stamp(2).unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().store_revision, Some(1));
    writer.commit().unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().store_revision, Some(2));

    writer.begin().unwrap();
    writer.stamp(3).unwrap();
    writer.begin().unwrap();
    writer.commit().unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().store_revision, Some(2));
}

#[test]
fn rit_a_rebuild_clears_the_stamp() {
    let (_dir, mut writer) = rebuilt("stamp-rebuild");
    writer.stamp(5).unwrap();
    writer.rebuild(&[node("n2", "other", "b.ts")]).unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().store_revision, None);
}

#[test]
fn no_corpus_yet_or_a_revision_past_sqlites_integers_is_an_error_writing_nothing() {
    let dir = TempDir::new("stamp-refused");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let err = writer.stamp(1).unwrap_err();
    assert!(err.contains("nothing to stamp"), "{err}");
    assert_eq!(meta_of(&writer.sidecar), None);

    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer.stamp(7).unwrap();
    let err = writer.stamp(u64::MAX).unwrap_err();
    assert!(err.contains("store revision"), "{err}");
    writer.begin().unwrap();
    assert!(writer.stamp(i64::MAX as u64 + 1).is_err());
    writer.commit().unwrap();
    assert_eq!(meta_of(&writer.sidecar).unwrap().store_revision, Some(7));
}

#[test]
fn stamping_a_format_one_sidecar_migrates_it_and_records_the_stamp() {
    let dir = TempDir::new("stamp-format-one");
    let sidecar = dir.join("ccting-search.db");
    format_one_sidecar(&sidecar);
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let version = sidecar_storage(&sidecar, 1.0)
        .unwrap()
        .current_schema_version_for(SEARCH_KIT_ID)
        .unwrap();
    assert_eq!(version, 1);
    writer.stamp(11).unwrap();
    let version = sidecar_storage(&sidecar, 1.0)
        .unwrap()
        .current_schema_version_for(SEARCH_KIT_ID)
        .unwrap();
    assert_eq!(version, SEARCH_SCHEMA_VERSION);
    let meta = meta_of(&sidecar).unwrap();
    assert_eq!((meta.documents, meta.store_revision), (2, Some(11)));
}
