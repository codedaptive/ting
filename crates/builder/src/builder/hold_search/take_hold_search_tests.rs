// codechi:test rit
use super::super::builder_test_support::{idle_shared, indexed_repo, repo};
use super::super::hold::Hold;
use super::take_hold_search::take_hold_search;
use ::search::search::corpus::SearchWriter;
use ::store::location::database_path;
use ::store::Store;
use super::super::builder_test_support::default_key;

/// A stamp no store in this test reaches, so a writer carrying it is the one the hold kept, not one opened.
const HOLD_STAMP: u64 = 999;

/// A writer on a sidecar of its own root, stamped `HOLD_STAMP`.
fn hold_writer(name: &str) -> SearchWriter {
    let db = database_path(&repo(name));
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[]).unwrap();
    writer.stamp(HOLD_STAMP).unwrap();
    writer
}

#[test]
fn take_hold_search_takes_the_holds_writer_or_opens_one_checked_against_the_store() {
    let root = indexed_repo("take-hold-search");
    let store = Store::open_writer(&database_path(&root)).unwrap();
    let revision = store.content_revision().unwrap();
    let (shared, _) = idle_shared("take-hold-search");
    // (key, hold generation, closed, writer on the hold, expected stamp of the taken writer, hold keeps its writer)
    let rows = [
        ("own", 3, false, true, HOLD_STAMP, false),
        ("none", 3, false, false, revision, false),
        ("closed", 3, true, true, revision, true),
        ("newer", 4, false, true, revision, true),
    ];
    for (key, hold_generation, closed, on_hold, stamp, keeps) in rows {
        let mut hold = Hold::opening(hold_generation);
        hold.closed = closed;
        hold.search = on_hold.then(|| hold_writer(&format!("take-hold-search-{key}")));
        shared.lock().holds.insert(default_key(key), hold);
        let mut taken = take_hold_search(&shared, &default_key(key), 3, &store).expect(key);
        assert_eq!(taken.stamped().unwrap(), Some(stamp), "{key}: the taken writer's stamp");
        assert_eq!(shared.lock().holds[&default_key(key)].search.is_some(), keeps, "{key}: the hold keeps its writer");
    }
}
