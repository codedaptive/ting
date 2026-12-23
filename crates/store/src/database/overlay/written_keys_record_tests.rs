// codechi:test zit
mod integration {
    use std::collections::{BTreeMap, HashSet};

    use persistence_kit::{StoragePredicate, TypedValue};
    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::written_keys::WrittenKeys;
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{edge, reference};
    use crate::{EdgeKey, ReferenceKey};

    #[test]
    fn record_keeps_both_sides_of_key_changes_and_stops_at_whole_table_writes() {
        let f = fixture("written-key-changes");
        let rows = f.layer.overlay.rows();
        let mut keys = WrittenKeys::default();
        for (table, column, change) in [
            ("edge_overrides", "source", "target"),
            ("reference_overrides", "from_node_id", "reference_name"),
            ("unresolved_refs", "from_node_id", "from_node_id"),
        ] {
            let values = BTreeMap::from([(change.into(), TypedValue::Text("new".into()))]);
            keys.record(rows.as_ref(), table, Some(&values), Some(&text_eq(table, column, "b1"))).unwrap();
        }
        assert_eq!(keys.edge_keys, ["b2", "new"].map(|id| EdgeKey::from(&edge("b1", id, EdgeKind::Calls, Some(3)))).into());
        assert_eq!(keys.reference_keys, ["replace", "new"].map(|name| ReferenceKey::from(&reference("b1", name, "b.ts"))).into());
        assert_eq!(keys.removed_rows, HashSet::from([1]));
        assert_eq!(keys.from_node_ids, HashSet::from(["b1".into(), "new".into()]));
        let values = BTreeMap::from([("id".into(), TypedValue::Int(17)), ("from_node_id".into(), TypedValue::Text("added".into()))]);
        keys.record(rows.as_ref(), "unresolved_refs", Some(&values), None).unwrap();
        assert!(keys.from_node_ids.contains("added"));
        assert_eq!(keys.removed_rows, HashSet::from([1, 17]));
        keys.record(rows.as_ref(), "nodes", None, Some(&StoragePredicate::IsTrue)).unwrap();
        assert!(!keys.gave_up);
        keys.record(rows.as_ref(), "unresolved_refs", Some(&values), Some(&StoragePredicate::IsTrue)).unwrap();
        assert!(keys.gave_up);
        let values = BTreeMap::from([("id".into(), TypedValue::Int(20))]);
        keys.record(rows.as_ref(), "unresolved_refs", Some(&values), None).unwrap();
        assert_eq!(keys.removed_rows, HashSet::from([1, 17]));
    }
}
