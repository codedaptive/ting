// codechi:test rit
use ::index::project_index::settle_search;
use ::shared::test_support::TempDir;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_settling_drops_a_failed_writer_but_keeps_a_current_one() {
    let root = TempDir::new("sync-entry-settle-search");
    let db = root.join("index.db");
    let writer = SearchWriter::open(&db).unwrap();
    let (kept, warning) = settle_search(Some(writer), &db, false);
    assert!(kept.is_some() && warning.is_none());
    let (kept, warning) = settle_search(kept, &db, true);
    assert!(kept.is_none() && warning.is_none());
    assert!(!search_sidecar_path(&db).exists());
    let (kept, warning) = settle_search(None, &db, true);
    assert!(kept.is_none() && warning.is_none());
}
