use std::path::Path;

use super::super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::DATABASE_FILENAME;
use ::store::Store;
use ::store::StoreBatch;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;

fn write_index(db: &Path, content_hash: &str) {
    let nodes = [node("n1", "kept", "a.ts")];
    let files = [FileRecord {
        path: "a.ts".into(),
        content_hash: content_hash.into(),
        language: Language::Typescript,
        size: 100,
        modified_at: 1_000,
        indexed_at: 1_000,
        node_count: 1,
        errors: None,
        generated: Some(false),
        test_level: None,
        reads_env: None,
    }];
    let batch = StoreBatch {
        nodes: &nodes,
        edges: &[],
        references: &[],
        files: &files,
    };
    let writer = Store::open_writer(db).unwrap();
    writer.finish_index_job(&batch, &[], 1_000).unwrap();
    writer.close().unwrap();
}

fn rebuilt(db: &Path) -> SearchWriter {
    let mut writer = SearchWriter::open(db).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer
}

fn nothing(_: &Path) {}

fn store_written(db: &Path) {
    write_index(db, "h-b");
}

fn discarded(db: &Path) {
    SearchWriter::open(db).unwrap().discard(db).unwrap();
}

#[test]
fn a_held_reader_is_current_only_while_its_stamp_is_the_stores_content_revision() {
    type Sidecar = fn(&Path, u64);
    type After = fn(&Path);
    let cases: [(&str, Sidecar, After, Result<bool, ()>); 5] = [
        (
            "stamped with the content revision",
            |db, revision| rebuilt(db).stamp_content_revision(revision).unwrap(),
            nothing,
            Ok(true),
        ),
        (
            "stamped with another content revision",
            |db, revision| rebuilt(db).stamp_content_revision(revision + 1).unwrap(),
            nothing,
            Ok(false),
        ),
        (
            "the same number stamped with no basis",
            |db, revision| rebuilt(db).stamp(revision).unwrap(),
            nothing,
            Ok(false),
        ),
        (
            "stamped with the content revision, then the store written",
            |db, revision| rebuilt(db).stamp_content_revision(revision).unwrap(),
            store_written,
            Ok(false),
        ),
        (
            "stamped with the content revision, then the sidecar discarded",
            |db, revision| rebuilt(db).stamp_content_revision(revision).unwrap(),
            discarded,
            Err(()),
        ),
    ];
    for (label, write_sidecar, after, current) in cases {
        let dir = TempDir::new("reader-is-current");
        let db = dir.join(DATABASE_FILENAME);
        write_index(&db, "h-a");
        let store = Store::open_reader(&db).unwrap();
        write_sidecar(&db, store.content_revision().unwrap());
        let mut reader = SearchReader::open(&db).unwrap().unwrap();
        after(&db);
        assert_eq!(reader.is_current(&store).map_err(drop), current, "{label}");
    }
}
