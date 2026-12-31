// codechi:test rit
use super::super::super::builder_test_support::{indexed_repo, node_id, repo, search_ids};
use ::index::project_index::open_hold_search;
use ::store::location::database_path;
use ::store::location::search_index_file_path;
use ::store::Store;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_a_root_with_no_sidecar_gets_one_rebuilt_from_its_index() {
    let root = indexed_repo("open-hold-search");
    let db = database_path(&root);
    assert_eq!(search_ids(&root, "a"), None, "the index was built with no sidecar");
    let store = Store::open_writer(&db).unwrap();
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some());
    assert_eq!(warning, None);
    assert!(search_index_file_path(&db).is_file());
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")));
}

#[test]
fn rit_an_unstamped_sidecar_already_there_is_rebuilt_from_its_index() {
    let root = indexed_repo("open-hold-search-there");
    let db = database_path(&root);
    SearchWriter::open(&db).unwrap().rebuild(&[]).unwrap();
    let store = Store::open_writer(&db).unwrap();
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some() && warning.is_none());
    // A rebuild clears the stamp, so the sidecar must be rebuilt from the index.
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")), "rebuilt");
    assert_eq!(writer.unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
}

#[test]
fn rit_a_sidecar_stamped_with_another_revision_is_rebuilt_from_its_index() {
    let root = indexed_repo("open-hold-search-stale");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let mut stale = SearchWriter::open(&db).unwrap();
    stale.rebuild(&[]).unwrap();
    stale.stamp(store.content_revision().unwrap() + 1).unwrap();
    drop(stale);
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some() && warning.is_none(), "{warning:?}");
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")), "rebuilt");
}

#[test]
fn rit_a_sidecar_stamped_with_the_index_content_revision_is_kept() {
    let root = repo("open-hold-search-current");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let bundle = ::index::extract_one(&root, "src/a.rs", &Default::default(), 7, &[]);
    ::index::write_bundles(&store, &[bundle]).unwrap();
    let mut current = SearchWriter::open(&db).unwrap();
    current.rebuild(&[]).unwrap();
    current.stamp_content_revision(store.content_revision().unwrap()).unwrap();
    drop(current);
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some() && warning.is_none(), "{warning:?}");
    assert_eq!(search_ids(&root, "a"), Some(vec![]), "in step with the index: not rebuilt");
}

#[test]
fn rit_a_sidecar_that_cannot_open_is_a_sidecar_failure_never_silent() {
    let root = indexed_repo("open-hold-search-blocked");
    let db = database_path(&root);
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_index_file_path(&db)).unwrap();
    let store = Store::open_writer(&db).unwrap();
    // `SearchWriter::open` keeps no connection and creates nothing, but looks at an existing sidecar read-only: if that
    // refuses the folder, the warning; else the writer meets the folder at its first write, which opens the sidecar.
    // Either way the failure is a sidecar one, and never silent.
    let failure = match open_hold_search(&store, &db) {
        (_, Some(warning)) => warning,
        (Some(mut writer), None) => writer.rebuild(&[]).expect_err("the first write meets the folder"),
        (None, None) => panic!("no writer and no warning"),
    };
    assert!(failure.starts_with("search sidecar:"), "{failure}");
    assert!(search_index_file_path(&db).is_dir(), "nothing written in the folder's place");
}
