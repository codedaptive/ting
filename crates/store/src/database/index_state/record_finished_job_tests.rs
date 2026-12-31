// codechi:test zit
//! `record_finished_job`: the count from 0 by one, the mark deleted, an unreadable count left as it is.

mod integration {
    use super::super::record_finished_job::record_finished_job;
    use crate::database::test_store::writer;
    use crate::StoreError;

    #[test]
    fn zit_record_finished_job() {
        // (case, stored count, mark set, expected new count or None for an error, count row after, mark after)
        let rows: [(&str, Option<&str>, bool, Option<u64>, Option<&str>, bool); 4] = [
            ("never-counted", None, false, Some(1), Some("1"), false),
            ("counted-on", Some("41"), false, Some(42), Some("42"), false),
            ("mark-cleared", Some("2"), true, Some(3), Some("3"), false),
            ("unreadable", Some("x"), true, None, Some("x"), true),
        ];
        for (case, stored, marked, expected, count_after, mark_after) in rows {
            let (_dir, store) = writer(case);
            if let Some(stored) = stored {
                store.set_metadata("write_count", stored, 1).unwrap();
            }
            if marked {
                store.set_metadata("index_incomplete", "5", 5).unwrap();
                store.mark_copied_in(5).unwrap();
            }
            let result = store.write_transaction(|rows| record_finished_job(rows, 9));
            match expected {
                Some(count) => assert_eq!(result.unwrap(), count, "{case}"),
                None => assert!(matches!(result, Err(StoreError::Row(_))), "{case}: {result:?}"),
            }
            assert_eq!(store.metadata("write_count").unwrap().as_deref(), count_after, "{case}");
            assert_eq!(store.metadata("index_incomplete").unwrap().is_some(), mark_after, "{case}");
            assert_eq!(store.metadata("copied_in").unwrap().is_some(), mark_after, "{case}");
        }
    }
}
