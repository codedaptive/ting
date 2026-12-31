// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use persistence_kit::TypedValue;
    use shared::EdgeKind;

    use super::super::hide_base_edge::hide_base_edge;
    use crate::database::test_store::{edge, writer};
    use crate::layer_file::OverrideCause;
    use crate::EdgeKey;

    #[test]
    fn zit_writes_the_key_columns_once_with_absent_coordinates_as_minus_one() {
        let (_dir, store) = writer("hide-base-edge");
        let causes = BTreeSet::from([OverrideCause::Name("b".into())]);
        let key = EdgeKey::from(&edge("a", "b", EdgeKind::References, None));
        assert!(store.write_transaction(|rows| hide_base_edge(rows, &key, &causes)).unwrap());
        assert!(!store.write_transaction(|rows| hide_base_edge(rows, &key, &causes)).unwrap());
        let rows = store
            .rows()
            .query_projected("edge_overrides", &["source", "target", "kind", "line", "col"], None, &[], None, None)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("source"), Some(&TypedValue::Text("a".into())));
        assert_eq!(rows[0].get("target"), Some(&TypedValue::Text("b".into())));
        assert_eq!(rows[0].get("kind"), Some(&TypedValue::Text("references".into())));
        assert_eq!(rows[0].get("line"), Some(&TypedValue::Int(-1)));
        assert_eq!(rows[0].get("col"), Some(&TypedValue::Int(-1)));
    }
}
