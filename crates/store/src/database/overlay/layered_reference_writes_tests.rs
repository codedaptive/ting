// codechi:test zit
mod integration {
    use persistence_kit::TypedValue;
    use crate::database::test_store::{reference, writer};
    use crate::{IndexLayer, LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch};

    #[test]
    fn zit_parking_base_reference_adds_override_and_moves_content_revision() {
        let (dir, base) = writer("write-reference-override");
        let value = reference("a", "missing", "a.ts");
        base.write_batch(&StoreBatch { references: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let before = layer.content_revision().unwrap();
        assert_eq!(ReferenceWrites::park_references_by_key(&layer, &[ReferenceKey::from(&value)]).unwrap(), 1);
        assert!(layer.content_revision().unwrap() > before);
        let rows = layer.overlay.rows().query_projected("reference_overrides", &["from_node_id", "reference_name"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("from_node_id"), Some(&TypedValue::Text("a".into())));
        assert_eq!(rows[0].get("reference_name"), Some(&TypedValue::Text("missing".into())));
    }
}
