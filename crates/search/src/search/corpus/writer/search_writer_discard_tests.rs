// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::node;

fn names(dir: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir.path)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn rit_discarding_its_own_sidecar_deletes_every_file_and_the_writer_starts_again() {
    let dir = TempDir::new("writer-discard");
    let db = dir.join(DATABASE_FILENAME);
    std::fs::write(&db, b"the store's").unwrap();
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer.discard(&search_index_file_path(&db)).unwrap();
    assert_eq!(names(&dir), [DATABASE_FILENAME]);

    writer.rebuild(&[node("n2", "y", "b.ts")]).unwrap();
    let ids: Vec<String> = docs_of(&writer.sidecar).into_iter().map(|d| d.0).collect();
    assert_eq!(ids, ["n2"]);
    assert!(dir.join("ccting-search-base-1.db").is_file());
}

#[test]
fn rit_discarding_another_missing_sidecar_leaves_own_sidecar_missing() {
    let dir = TempDir::new("writer-discard-missing");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let other = TempDir::new("writer-discard-other");
    writer.discard(&search_index_file_path(&other.join(DATABASE_FILENAME))).unwrap();
    assert!(!writer.sidecar.exists());
}
