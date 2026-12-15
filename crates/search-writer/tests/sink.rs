use shared::test_support::TempDir;
use store_location::DATABASE_FILENAME;

#[test]
fn durable_search_sink() {
    let root = TempDir::new("sink-contract");
    let db = root.join(DATABASE_FILENAME);
    let mut writer = search_writer::SearchWriter::open(&db).unwrap();
    search_sink_api::contracts::check(&mut writer, &db, true, true, &mut || {});
}
