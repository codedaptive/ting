// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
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
fn rit_discarding_a_graph_search_keeps_the_store_and_removes_all_search_files() {
    let dir = TempDir::new("writer-discard-graph");
    let graphs = dir.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let db = graphs.join("aaaa.db");
    std::fs::write(&db, b"the store's").unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer.replace_file("b.ts", &[node("n2", "beta", "b.ts")]).unwrap();
    writer.commit().unwrap();
    for name in ["aaaa.search.db", "aaaa.search-delta.db", "aaaa.search-base-1.db"] {
        assert!(graphs.join(name).is_file(), "missing {name}");
    }
    writer.discard(&db).unwrap();
    assert_eq!(std::fs::read(&db).unwrap(), b"the store's");
    for name in ["aaaa.search.db", "aaaa.search-delta.db", "aaaa.search-base-1.db"] {
        assert!(!graphs.join(name).exists(), "still present: {name}");
    }
}

#[test]
fn rit_discarding_its_own_sidecar_deletes_every_file_and_the_writer_starts_again() {
    let dir = TempDir::new("writer-discard");
    let db = dir.join(DATABASE_FILENAME);
    std::fs::write(&db, b"the store's").unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer.discard(&db).unwrap();
    assert_eq!(names(&dir), [DATABASE_FILENAME]);

    writer.rebuild(&[node("n2", "y", "b.ts")]).unwrap();
    let ids: Vec<String> = docs_of(&writer.sidecar).into_iter().map(|d| d.0).collect();
    assert_eq!(ids, ["n2"]);
    assert!(dir.join("ccting-search-base-1.db").is_file());
}

#[test]
fn rit_discarding_another_missing_sidecar_leaves_own_sidecar_missing() {
    let dir = TempDir::new("writer-discard-missing");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    let other = TempDir::new("writer-discard-other");
    writer.discard(&other.join(DATABASE_FILENAME)).unwrap();
    assert!(!writer.sidecar.exists());
}
