// codechi:test zit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

/// What the sidecar's meta row holds: (stamp, marker, delta generation).
type Stamped = (Option<u64>, bool, i64);

#[test]
fn the_stamp_and_its_marker_are_written_held_by_a_batch_and_cleared_by_a_rebuild() {
    type Steps = fn(&mut SearchWriter);
    let cases: [(&str, Steps, Stamped); 5] = [
        (
            "outside a batch, written at once, no new generation",
            |w| w.stamp_content_revision(42).unwrap(),
            (Some(42), true, 1),
        ),
        (
            "inside a batch, held until commit",
            |w| {
                w.begin().unwrap();
                w.stamp_content_revision(2).unwrap();
            },
            (None, false, 1),
        ),
        (
            "inside a batch, written by commit",
            |w| {
                w.begin().unwrap();
                w.stamp_content_revision(2).unwrap();
                w.commit().unwrap();
            },
            (Some(2), true, 2),
        ),
        (
            "dropped with the batch",
            |w| {
                w.stamp_content_revision(1).unwrap();
                w.begin().unwrap();
                w.stamp_content_revision(3).unwrap();
                w.begin().unwrap();
                w.commit().unwrap();
            },
            (Some(1), true, 2),
        ),
        (
            "a rebuild clears both",
            |w| {
                w.stamp_content_revision(5).unwrap();
                w.rebuild(&[node("n2", "other", "b.ts")]).unwrap();
            },
            (None, false, 2),
        ),
    ];
    for (label, steps, expected) in cases {
        let dir = TempDir::new("stamp-content-revision");
        let mut writer =
            SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
        writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
        steps(&mut writer);
        let meta = meta_of(&writer.sidecar).unwrap();
        assert_eq!(
            (meta.store_revision, meta.content_basis, meta.delta_generation),
            expected,
            "{label}"
        );
    }
}

#[test]
fn no_corpus_yet_or_a_revision_past_sqlites_integers_is_an_error_writing_nothing() {
    let dir = TempDir::new("stamp-content-revision-refused");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let err = writer.stamp_content_revision(1).unwrap_err();
    assert!(err.contains("nothing to stamp"), "{err}");
    assert_eq!(meta_of(&writer.sidecar), None);

    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer.stamp_content_revision(7).unwrap();
    let err = writer.stamp_content_revision(u64::MAX).unwrap_err();
    assert!(err.contains("store revision"), "{err}");
    writer.begin().unwrap();
    assert!(writer.stamp_content_revision(i64::MAX as u64 + 1).is_err());
    writer.commit().unwrap();
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!((meta.store_revision, meta.content_basis), (Some(7), true));
}
