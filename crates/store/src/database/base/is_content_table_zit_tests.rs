// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;

    use crate::database::test_store::writer;
    use crate::StoreError;

    #[test]
    fn zit_committed_content_table_writes_move_the_content_revision() {
        let text = |value: &str| TypedValue::Text(value.into());
        let cases = [
            ("layer_held_paths", vec![("path", text("a.ts")), ("blob_id", text("blob"))], true),
            ("layer_node_pairs", vec![("layer_node_id", text("new")), ("base_node_id", text("old"))], true),
            ("edge_override_causes", vec![("source", text("s")), ("target", text("t")), ("kind", text("calls")), ("line", TypedValue::Int(1)), ("col", TypedValue::Int(2)), ("cause", text("name"))], true),
            ("reference_override_causes", vec![("from_node_id", text("s")), ("reference_name", text("name")), ("reference_kind", text("calls")), ("line", TypedValue::Int(1)), ("col", TypedValue::Int(2)), ("cause", text("name"))], true),
            ("name_segment_vocab", vec![("segment", text("alpha")), ("name", text("alpha"))], true),
            ("layers_below", vec![("depth", TypedValue::Int(1)), ("identity", text("id")), ("commit", text("commit")), ("scope_digest", text("scope"))], false),
            ("layer_search_totals", vec![("side", text("own")), ("documents", TypedValue::Int(1)), ("tokens", TypedValue::Int(2))], false),
        ];
        let mut failures = Vec::new();
        for (table, values, changes) in cases {
            if std::panic::catch_unwind(|| {
                let (_dir, store) = writer(table);
                let before = store.content_revision().unwrap();
                let values: BTreeMap<_, _> = values.into_iter().map(|(key, value)| (key.into(), value)).collect();
                store.write_transaction(|rows| {
                    rows.insert(table, values).map_err(StoreError::Kit)?;
                    Ok(())
                }).unwrap();
                let after = store.content_revision().unwrap();
                if changes {
                    assert!(after > before, "{table}: {before} -> {after}");
                } else {
                    assert_eq!(after, before, "{table}");
                }
            }).is_err() {
                failures.push(table);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
