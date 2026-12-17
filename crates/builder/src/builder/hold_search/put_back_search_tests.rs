// codechi:test rit
use super::super::builder_test_support::{idle_shared, repo};
use super::super::hold::Hold;
use super::put_back_search::put_back_search;
use ::store::location::database_path;
use ::search::search::corpus::SearchWriter;
use super::super::builder_test_support::default_key;

fn writer(root: &std::path::Path) -> SearchWriter {
    let db = database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    SearchWriter::open(&db).unwrap()
}

#[test]
fn the_writer_goes_back_to_the_hold_it_came_from() {
    let root = repo("put-back-search-repo");
    let (shared, _) = idle_shared("put-back-search");
    shared.lock().holds.insert(default_key("r"), Hold::opening(3));
    put_back_search(&shared, &default_key("r"), 3, Some(writer(&root)));
    assert!(shared.lock().holds[&default_key("r")].search.is_some());
}

#[test]
fn a_released_or_replaced_hold_does_not_get_it() {
    let closed_root = repo("put-back-search-closed");
    let newer_root = repo("put-back-search-newer");
    let missing_root = repo("put-back-search-missing");
    let (shared, _) = idle_shared("put-back-search-gone");
    let mut closed = Hold::opening(3);
    closed.closed = true;
    shared.lock().holds.insert(default_key("closed"), closed);
    shared.lock().holds.insert(default_key("newer"), Hold::opening(4));
    put_back_search(&shared, &default_key("closed"), 3, Some(writer(&closed_root)));
    put_back_search(&shared, &default_key("newer"), 3, Some(writer(&newer_root)));
    put_back_search(&shared, &default_key("missing"), 3, Some(writer(&missing_root)));
    let state = shared.lock();
    assert!(state.holds[&default_key("closed")].search.is_none() && state.holds[&default_key("newer")].search.is_none());
}
