// codechi:test zit
//! `Store::begin_index_job`: the mark as its own commit, moving neither revision; a reader is refused.

mod integration {
    use crate::database::test_store::seeded;
    use crate::{Store, StoreError};

    #[test]
    fn zit_begin_index_job() {
        for case in ["writer", "reader"] {
            let (_dir, writer) = seeded(case);
            let revision = writer.revision().unwrap();
            let content = writer.content_revision().unwrap();
            let reader = Store::open_reader(writer.path()).unwrap();
            let store = if case == "reader" { &reader } else { &writer };
            let result = store.begin_index_job(123);
            let marked = case == "writer";
            match case {
                "writer" => assert!(result.is_ok(), "{case}: {result:?}"),
                _ => assert!(matches!(result, Err(StoreError::ReadOnly)), "{case}"),
            }
            assert_eq!(writer.metadata("index_incomplete").unwrap(), marked.then(|| "123".into()), "{case}");
            assert_eq!(writer.revision().unwrap(), revision, "{case}");
            assert_eq!(writer.content_revision().unwrap(), content, "{case}");
            let raw = rusqlite::Connection::open(writer.path()).unwrap();
            let stamp: Option<i64> = raw
                .query_row("SELECT updated_at FROM project_metadata WHERE key='index_incomplete'", [], |r| r.get(0))
                .optional()
                .unwrap();
            assert_eq!(stamp, marked.then_some(123), "{case}");
        }
    }

    use rusqlite::OptionalExtension;
}
