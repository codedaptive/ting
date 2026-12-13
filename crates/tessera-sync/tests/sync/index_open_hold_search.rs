use ::index_project::open_hold_search;
use ::shared::test_support::TempDir;
use ::store_handle::Store;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_new_writer_is_rebuilt_and_stamped_from_its_store", move || {
        let root = TempDir::new("sync-entry-open-search");
        let db = root.join("index.db");
        let store = Store::open_writer(&db).unwrap();
        let (writer, warning) = open_hold_search(&store, &db);
        assert!(warning.is_none());
        assert_eq!(
            writer.unwrap().stamped().unwrap(),
            Some(store.content_revision().unwrap())
        );
    });
}
