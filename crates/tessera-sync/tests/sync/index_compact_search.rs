use ::index_project::compact_search;
use ::shared::test_support::TempDir;
use ::store_handle::Store;
use ::search_writer::SearchWriter;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_small_delta_needs_no_compaction_or_stamp_change", move || {
        let root = TempDir::new("sync-entry-compact-search");
        let db = root.join("index.db");
        let store = Store::open_writer(&db).unwrap();
        let mut writer = SearchWriter::open(&db).unwrap();
        writer.rebuild(&[]).unwrap();
        assert_eq!(compact_search(&store, &mut writer), None);
        assert_eq!(writer.stamped().unwrap(), None);
    });
}
