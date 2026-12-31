// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use persistence_kit::TypedValue;

    use super::super::hide_base_reference::hide_base_reference;
    use crate::database::test_store::{reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::ReferenceKey;

    #[test]
    fn zit_writes_the_key_columns_once() {
        let (_dir, store) = writer("hide-base-reference");
        let causes = BTreeSet::from([OverrideCause::Name("b".into())]);
        let key = ReferenceKey::from(&reference("a", "util.get", "a.ts"));
        assert!(store.write_transaction(|rows| hide_base_reference(rows, &key, &causes)).unwrap());
        assert!(!store.write_transaction(|rows| hide_base_reference(rows, &key, &causes)).unwrap());
        let columns = ["from_node_id", "reference_name", "reference_kind", "line", "col"];
        let rows = store.rows().query_projected("reference_overrides", &columns, None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("from_node_id"), Some(&TypedValue::Text("a".into())));
        assert_eq!(rows[0].get("reference_name"), Some(&TypedValue::Text("util.get".into())));
        assert_eq!(rows[0].get("reference_kind"), Some(&TypedValue::Text("calls".into())));
        assert_eq!(rows[0].get("line"), Some(&TypedValue::Int(1)));
        assert_eq!(rows[0].get("col"), Some(&TypedValue::Int(2)));
    }
}
