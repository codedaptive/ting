// codechi:test zit
use std::path::Path;

use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;

fn rebuilt(db: &Path) -> SearchWriter {
    let mut writer = SearchWriter::open(&search_index_file_path(db)).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer
}

#[test]
fn answers_the_committed_stamp_only_when_marked_as_the_content_revision() {
    type Writer = fn(&Path) -> SearchWriter;
    let cases: [(&str, Writer, Option<u64>); 7] = [
        ("no corpus yet", |db| SearchWriter::open(&search_index_file_path(db)).unwrap(), None),
        ("rebuilt, unstamped", rebuilt, None),
        (
            "a plain stamp",
            |db| {
                let mut writer = rebuilt(db);
                writer.stamp(8).unwrap();
                writer
            },
            None,
        ),
        (
            "a content revision stamp",
            |db| {
                let mut writer = rebuilt(db);
                writer.stamp_content_revision(8).unwrap();
                writer
            },
            Some(8),
        ),
        (
            "held by an open batch",
            |db| {
                let mut writer = rebuilt(db);
                writer.begin().unwrap();
                writer.stamp_content_revision(8).unwrap();
                writer
            },
            None,
        ),
        (
            "rebuilt after a content revision stamp",
            |db| {
                let mut writer = rebuilt(db);
                writer.stamp_content_revision(8).unwrap();
                writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
                writer
            },
            None,
        ),
        (
            "read-only, no connections open",
            |db| {
                rebuilt(db).stamp_content_revision(9).unwrap();
                SearchWriter::open(&search_index_file_path(db)).unwrap()
            },
            Some(9),
        ),
    ];
    for (label, writer, expected) in cases {
        let dir = TempDir::new("stamped-content-revision");
        let mut writer = writer(&dir.join(DATABASE_FILENAME));
        assert_eq!(writer.stamped_content_revision().unwrap(), expected, "{label}");
    }
}
