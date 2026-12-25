// codechi:test zit
use ::search::search::corpus::{SearchReader, SearchWriter};
use ::shared::test_support::TempDir;
use ::shared::NodeKind;
use ::store::location::search_index_file_path;

use crate::project::node;

#[test]
fn zit_two_graphs_keep_separate_search_files_and_readers() {
    let dir = TempDir::new("two-graphs-search");
    let graphs = dir.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let search_a = search_index_file_path(&graphs.join("aaaa.db"));
    let search_b = search_index_file_path(&graphs.join("bbbb.db"));
    let mut a = SearchWriter::open(&search_a).unwrap();
    let mut b = SearchWriter::open(&search_b).unwrap();
    a.rebuild(&[
        node("a1", NodeKind::Function, "apple", "a.rs", 1),
        node("a2", NodeKind::Function, "apricot", "a.rs", 2),
    ]).unwrap();
    b.rebuild(&[
        node("b1", NodeKind::Function, "banana", "b.rs", 1),
        node("b2", NodeKind::Function, "blueberry", "b.rs", 2),
    ]).unwrap();
    a.begin().unwrap();
    a.replace_file("delta-a.rs", &[node("a3", NodeKind::Function, "avocado", "delta-a.rs", 1)]).unwrap();
    a.commit().unwrap();
    b.begin().unwrap();
    b.replace_file("delta-b.rs", &[node("b3", NodeKind::Function, "blackberry", "delta-b.rs", 1)]).unwrap();
    b.commit().unwrap();

    for name in [
        "aaaa.search.db",
        "aaaa.search-delta.db",
        "aaaa.search-base-1.db",
        "bbbb.search.db",
        "bbbb.search-delta.db",
        "bbbb.search-base-1.db",
    ] {
        assert!(graphs.join(name).exists(), "missing {name}");
    }
    assert!(std::fs::read_dir(&graphs).unwrap().all(|entry| {
        !entry.unwrap().file_name().to_string_lossy().starts_with("ccting-search")
    }));

    a.rebuild(&[node("a4", NodeKind::Function, "almond", "a.rs", 1)]).unwrap();
    assert!(!graphs.join("aaaa.search-base-1.db").exists());
    assert!(graphs.join("aaaa.search-base-2.db").exists());
    assert!(graphs.join("bbbb.search-base-1.db").exists());
    assert!(graphs.join("bbbb.search-delta.db").exists());
    let mut reader = SearchReader::open(&search_b).unwrap().unwrap();
    assert_eq!(reader.phrase_matches(&["banana".into()], true).unwrap().ids, ["b1"]);
    assert_eq!(reader.phrase_matches(&["blackberry".into()], true).unwrap().ids, ["b3"]);
}
