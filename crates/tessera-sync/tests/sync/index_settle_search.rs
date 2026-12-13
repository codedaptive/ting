use ::index_project::settle_search;
use ::shared::test_support::TempDir;
use ::search_sidecar::search_sidecar_path;
use ::search_writer::SearchWriter;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_settling_drops_a_failed_writer_but_keeps_a_current_one", move || {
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
    });
}
