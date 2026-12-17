// codechi:test rit
mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use persistence_kit::TypedValue::Int;

    use super::super::reference_key_rows::reference_key_rows;
    use crate::database::test_store::{reference, writer};
    use crate::database::StoreBatch;
    use crate::ReferenceKey;

    #[test]
    fn zit_selects_only_the_row_with_every_key_column() {
        let (_dir, store) = writer("reference-key-rows");
        let keyed = reference("a", "util.greet", "a.ts");
        let mut other_line = keyed.clone();
        other_line.line = 3;
        let mut other_col = keyed.clone();
        other_col.column = 5;
        let refs = [keyed, other_line, other_col];
        store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        let key = ReferenceKey {
            from_node_id: "a".into(),
            reference_name: "util.greet".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            col: 2,
        };
        let rows = store
            .rows()
            .query_projected("unresolved_refs", &["line", "col"], Some(&reference_key_rows(&key)), &[], None, None)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("line"), Some(&Int(1)));
        assert_eq!(rows[0].get("col"), Some(&Int(2)));
    }
}
