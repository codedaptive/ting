// codechi:test rit
use std::path::Path;

use super::super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::shared::FileRecord;
use ::shared::Language;
use ::store::location::DATABASE_FILENAME;
use ::store::Store;
use ::store::StoreBatch;
use crate::search::corpus::corpus_test_support::format_two_sidecar;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;

fn write_index(db: &Path) {
    let nodes = [node("n1", "kept", "a.ts")];
    let files = [FileRecord {
        path: "a.ts".into(),
        content_hash: "h-a".into(),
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

#[test]
fn a_current_graph_store_opens_its_named_search_file() {
    let dir = TempDir::new("reader-open-current-graph");
    let graphs = dir.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let db = graphs.join("aaaa.db");
    write_index(&db);
    let store = Store::open_reader(&db).unwrap();
    rebuilt(&db)
        .stamp_content_revision(store.content_revision().unwrap())
        .unwrap();
    assert!(graphs.join("aaaa.search.db").is_file());
    let mut reader = SearchReader::open_current(&db, &store).unwrap().unwrap();
    assert_eq!(reader.phrase_matches(&["kept".into()], false).unwrap().ids, ["n1"]);
}

#[test]
fn only_a_sidecar_stamped_with_the_stores_content_revision_opens() {
    type Sidecar = fn(&Path, u64);
    let cases: [(&str, Sidecar, bool); 6] = [
        (
            "stamped with the content revision",
            |db, revision| rebuilt(db).stamp_content_revision(revision).unwrap(),
            true,
        ),
        (
            "stamped with another content revision",
            |db, revision| rebuilt(db).stamp_content_revision(revision + 1).unwrap(),
            false,
        ),
        (
            "the same number stamped with no basis",
            |db, revision| rebuilt(db).stamp(revision).unwrap(),
            false,
        ),
        ("unstamped after a rebuild", |db, _| drop(rebuilt(db)), false),
        (
            "a format-two sidecar",
            |db, _| format_two_sidecar(&db.with_file_name("ccting-search.db")),
            false,
        ),
        ("no sidecar", |_, _| (), false),
    ];
    for (label, write_sidecar, current) in cases {
        let dir = TempDir::new("reader-open-current");
        let db = dir.join(DATABASE_FILENAME);
        write_index(&db);
        let store = Store::open_reader(&db).unwrap();
        let revision = store.content_revision().unwrap();
        write_sidecar(&db, revision);
        let opened = SearchReader::open_current(&db, &store).unwrap();
        assert_eq!(
            opened.map(|mut reader| reader.store_revision()),
            current.then_some(Some(revision)),
            "{label}"
        );
    }
}
