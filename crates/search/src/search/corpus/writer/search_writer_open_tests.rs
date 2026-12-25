// codechi:test rit
use std::path::Path;

use persistence_kit::{SchemaDeclaration, Storage};

use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::corpus_test_support::format_one_sidecar;
use crate::search::corpus::corpus_test_support::format_two_sidecar;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::corpus_test_support::padded_legacy_sidecar;
use crate::search::corpus::corpus_test_support::sqlite_columns;
use crate::search::corpus::corpus_test_support::sqlite_objects;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_storage::sidecar_storage;
use crate::search::corpus::SearchReader;

fn version_of(sidecar: &Path) -> i32 {
    sidecar_storage(sidecar, 1.0)
        .unwrap()
        .current_schema_version_for(SEARCH_KIT_ID)
        .unwrap()
}

/// What the sidecar at `sidecar` holds that format 3 removed: whether `search_terms` is a table, and whether
/// `search_meta` has `delta_pads`.
fn format_two_leftovers(sidecar: &Path) -> (bool, bool) {
    (
        sqlite_objects(sidecar, "table").contains(&"search_terms".to_string()),
        sqlite_columns(sidecar, "search_meta").contains(&"delta_pads".to_string()),
    )
}

fn alpha_ids(db: &Path) -> Vec<String> {
    let mut reader = SearchReader::open(db).unwrap().unwrap();
    reader
        .phrase_matches(&["alpha".to_string()], false)
        .unwrap()
        .ids
}

type PaddedAnswers = (Vec<String>, Vec<String>, (i64, i64), Vec<String>, Option<u64>);

fn padded_answers(db: &Path) -> PaddedAnswers {
    let mut reader = SearchReader::open(db).unwrap().unwrap();
    let meta = meta_of(&db.with_file_name("ccting-search.db")).unwrap();
    let token = |text: &str| vec![text.to_string()];
    (
        reader.phrase_matches(&token("alpha"), true).unwrap().ids,
        reader.phrase_matches(&token("gamma"), false).unwrap().ids,
        (meta.documents, meta.total_tokens),
        reader.expand_prefix("").unwrap(),
        reader.store_revision(),
    )
}

#[test]
fn a_padded_format_one_sidecar_migrates_on_first_write_and_keeps_its_answers() {
    let dir = TempDir::new("writer-open-padded-format-one");
    let db = dir.join(DATABASE_FILENAME);
    let sidecar = dir.join("ccting-search.db");
    padded_legacy_sidecar(&sidecar, 1);
    assert_eq!(version_of(&sidecar), 1);
    assert_eq!(format_two_leftovers(&sidecar), (true, true));
    let expected: PaddedAnswers = (
        vec!["n1".to_string(), "n3".to_string()],
        vec!["n2".to_string()],
        (3, 4),
        ["alpha", "alphabet", "beta", "gamma"]
            .map(String::from)
            .to_vec(),
        None,
    );
    assert_eq!(padded_answers(&db), expected);

    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(version_of(&sidecar), 1);
    writer.begin().unwrap();
    drop(writer);
    assert_eq!(version_of(&sidecar), 4);
    assert_eq!(format_two_leftovers(&sidecar), (false, false));
    assert_eq!(padded_answers(&db), expected);
}

#[test]
fn opening_a_graph_store_writes_its_named_search_file() {
    let dir = TempDir::new("writer-open-graph");
    let graphs = dir.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let mut writer = SearchWriter::open(&graphs.join("aaaa.db")).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    assert!(graphs.join("aaaa.search.db").is_file());
    assert!(std::fs::read_dir(&graphs).unwrap().all(|entry| {
        !entry.unwrap().file_name().to_string_lossy().starts_with("ccting-search")
    }));
}

#[test]
fn opening_keeps_the_sidecar_path_without_creating_files() {
    let dir = TempDir::new("writer-open");
    let writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    assert_eq!(writer.sidecar, dir.join("ccting-search.db"));
    assert_eq!(std::fs::read_dir(&dir.path).unwrap().count(), 0);
}

#[test]
fn first_write_creates_a_format_four_sidecar_without_legacy_fields() {
    let dir = TempDir::new("writer-open-format-four");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    assert!(!writer.sidecar.exists());
    writer.begin().unwrap();
    assert_eq!(version_of(&writer.sidecar), 4);
    assert_eq!(format_two_leftovers(&writer.sidecar), (false, false));
}

#[test]
fn first_write_migrates_format_two_keeping_its_meta_and_answers() {
    let dir = TempDir::new("writer-open-format-two");
    let db = dir.join(DATABASE_FILENAME);
    let sidecar = dir.join("ccting-search.db");
    format_two_sidecar(&sidecar);
    assert_eq!(format_two_leftovers(&sidecar), (true, true));
    let before = alpha_ids(&db);
    assert_eq!(before, ["n1"]);

    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(version_of(&sidecar), 2);
    writer.begin().unwrap();
    assert_eq!(version_of(&sidecar), 4);
    assert_eq!(format_two_leftovers(&sidecar), (false, false));
    let meta = meta_of(&sidecar).unwrap();
    assert_eq!(
        (
            meta.documents,
            meta.total_tokens,
            meta.base_generation,
            meta.delta_generation,
            meta.store_revision,
            meta.content_basis
        ),
        (2, 6, 0, 1, Some(5), false)
    );
    drop(writer);
    assert_eq!(alpha_ids(&db), before);
}

#[test]
fn first_write_migrates_format_one_through_both_steps() {
    let dir = TempDir::new("writer-open-format-one");
    let sidecar = dir.join("ccting-search.db");
    format_one_sidecar(&sidecar);
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    assert_eq!(version_of(&sidecar), 1);
    writer.begin().unwrap();
    assert_eq!(version_of(&sidecar), 4);
    assert_eq!(format_two_leftovers(&sidecar), (false, false));
    let meta = meta_of(&sidecar).unwrap();
    assert_eq!((meta.documents, meta.store_revision), (2, None));
}

#[test]
fn a_sidecar_a_newer_tessera_wrote_is_refused() {
    let dir = TempDir::new("writer-open-newer");
    let storage = sidecar_storage(&dir.join("ccting-search.db"), 1.0).unwrap();
    let newer = SchemaDeclaration::new(SEARCH_KIT_ID, SEARCH_SCHEMA_VERSION + 1, vec![]);
    storage.open(&newer).unwrap();
    drop(storage);
    let Err(err) = SearchWriter::open(&dir.join(DATABASE_FILENAME)) else {
        panic!("a newer sidecar opened");
    };
    assert!(err.contains("newer"), "{err}");
}
