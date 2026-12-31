// codechi:test zit

mod integration {
    use std::collections::BTreeMap;

    use ::shared::{EdgeKind, Language};
    use persistence_kit::{RowStore, TypedValue};
    use crate::database::base::store_error::StoreError;
    use crate::database::counts::value_counts::value_counts;
    use crate::database::explore::record_reads::record_reads;
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::seeded;
    use crate::row::RowError;

    #[test]
    fn zit_counts_each_value_that_has_rows() {
        let (_dir, store) = seeded("value-counts");
        let kinds = [EdgeKind::Contains, EdgeKind::Calls, EdgeKind::References];
        let counts = value_counts(
            store.rows().as_ref(),
            "edges",
            "kind",
            &kinds,
            EdgeKind::as_str,
        )
        .expect("count");
        assert_eq!(counts, [(EdgeKind::Calls, 3), (EdgeKind::References, 1)]);
    }

    type Count = fn(&dyn RowStore) -> Result<usize, StoreError>;

    #[test]
    fn zit_counts_refuse_unknown_enum_text() {
        let cases: [(&str, &'static str, (&str, &str), &str, Count); 2] = [
            ("edges", "kind", ("target", "a1"), "teleports", |rows| {
                value_counts(rows, "edges", "kind", EdgeKind::ALL, EdgeKind::as_str).map(|counts| counts.len())
            }),
            ("files", "language", ("path", "b.ts"), "klingon", |rows| {
                value_counts(rows, "files", "language", Language::ALL, Language::as_str).map(|counts| counts.len())
            }),
        ];
        for (table, column, (key, at), unknown, count) in cases {
            let (_dir, store) = seeded("value-counts-unknown");
            let values = BTreeMap::from([(column.to_string(), TypedValue::Text(unknown.to_string()))]);
            store.rows().update(table, values, &text_eq(table, key, at)).expect("write the unknown text");
            let found = count(store.rows().as_ref());
            assert!(
                matches!(
                    &found,
                    Err(StoreError::Row(RowError::UnknownValue { column: refused, value }))
                        if *refused == column && value == unknown
                ),
                "{table}.{column}: {found:?}"
            );
        }
    }

    #[test]
    fn zit_counts_on_a_clean_index_make_no_naming_read() {
        let cases: [(&str, &str, Count); 2] = [
            ("files", "language", |rows| {
                value_counts(rows, "files", "language", Language::ALL, Language::as_str).map(|counts| counts.len())
            }),
            ("edges", "kind", |rows| {
                value_counts(rows, "edges", "kind", EdgeKind::ALL, EdgeKind::as_str).map(|counts| counts.len())
            }),
        ];
        for (table, column, count) in cases {
            let (_dir, store) = seeded("value-counts-clean");
            let reads = record_reads(&store);
            let found = count(store.rows().as_ref());
            assert!(found.is_ok(), "{table}.{column}: {found:?}");
            let reads = reads.lock().unwrap();
            assert!(
                reads.iter().all(|(read, columns)| read == table && *columns == ["count"]),
                "{table}.{column}: {reads:?}"
            );
        }
    }
}
