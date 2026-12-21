// codechi:test rit
mod integration {
    use super::super::layered_failed_references_named_tests::fixture;
    use super::super::visible_base_key_rows::visible_base_key_rows;
    use crate::database::test_store::reference;
    use crate::ReferenceKey;

    #[test]
    fn ignores_other_keys_on_same_node_and_hidden_rows() {
        let f = fixture("visible-key-rows");
        let keys = [("b", "pkg.keep"), ("b", "pkg.copied"), ("gone", "pkg.tomb")]
            .map(|(id, name)| ReferenceKey::from(&reference(id, name, "s.ts"))).into();
        let shadow = f.layer.shadowed_reads().unwrap();
        let rows = visible_base_key_rows(&*f.layer.base, &shadow, &keys, None).unwrap().value;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].reference_name, "pkg.keep");
    }
}
