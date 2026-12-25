// codechi:test rit
use std::path::Path;

use super::super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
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
    let mut writer = SearchWriter::open(&search_index_file_path(db)).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer
}

fn nothing(_: &Path) {}

fn store_written(db: &Path) {
    write_index(db, "h-b");
}

fn discarded(db: &Path) {
    let search = search_index_file_path(db);
    SearchWriter::open(&search).unwrap().discard(&search).unwrap();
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
        let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
        after(&db);
        assert_eq!(reader.is_current(&store).map_err(drop), current, "{label}");
    }
}

#[test]
fn a_reader_checked_current_answers_phrases_only_from_the_stamp_it_matched() {
    type SidecarWrite = fn(&Path, u64);
    let restamped: SidecarWrite =
        |db, revision| SearchWriter::open(db).unwrap().stamp_content_revision(revision + 1).unwrap();
    let basis_dropped: SidecarWrite =
        |db, revision| SearchWriter::open(db).unwrap().stamp(revision).unwrap();
    let kept = || Ok(vec!["n1".to_string()]);
    let cases: [(&str, bool, SidecarWrite, Result<Vec<String>, ()>); 4] = [
        ("checked, sidecar unchanged", true, |_, _| {}, kept()),
        ("checked, then another content revision", true, restamped, Err(())),
        ("checked, then the same number with no basis", true, basis_dropped, Err(())),
        ("never checked, then another content revision", false, restamped, kept()),
    ];
    let mut wrong = Vec::new();
    for (label, checked, write_sidecar, expected) in cases {
        let dir = TempDir::new("reader-checked-stamp");
        let db = dir.join(DATABASE_FILENAME);
        write_index(&db, "h-a");
        let store = Store::open_reader(&db).unwrap();
        let revision = store.content_revision().unwrap();
        rebuilt(&db).stamp_content_revision(revision).unwrap();
        let mut reader = SearchReader::open(&db).unwrap().unwrap();
        if checked {
            assert_eq!(reader.is_current(&store), Ok(true), "{label}");
        }
        write_sidecar(&db, revision);
        let found = reader.phrase_matches(&["kept".to_string()], false).map(|m| m.ids).map_err(drop);
        if found != expected {
            wrong.push((label, found, expected));
        }
    }
    assert!(wrong.is_empty(), "(row, found, expected): {wrong:?}");
}
