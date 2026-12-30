// codechi:test rit
use ::index::project_index::compact_search;
use ::shared::test_support::TempDir;
use ::store::Store;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_a_small_delta_needs_no_compaction_or_stamp_change() {
    let root = TempDir::new("sync-entry-compact-search");
    let db = root.join("index.db");
    let store = Store::open_writer(&db).unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[]).unwrap();
    assert_eq!(compact_search(&store, &mut writer), None);
    assert_eq!(writer.stamped().unwrap(), None);
}
