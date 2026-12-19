// codechi:test rit
mod integration {
    use persistence_kit::TypedValue::Int;
    use super::super::copy_base_rows::copy_base_rows;
    use crate::database::query::ascending::ascending;
    use crate::database::test_store::{reference, writer};
    use crate::LayeredStore;

    #[test]
    fn copies_number_each_key_separately_and_apply_extra_values() {
        let (dir, base) = writer("copy-base-rows");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let refs = ["x", "y", "x"].map(|name| reference("a", name, "a.ts"));
        layer.overlay.write_transaction(|rows| copy_base_rows(rows, &refs, |r| {
            (r.reference_name == "y").then(|| [("module_parked".into(), Int(1))].into())
        })).unwrap();
        let rows = layer.overlay.rows().query_projected("unresolved_refs", &["copy_ordinal", "module_parked"],
            None, &ascending("unresolved_refs", &["id"]), None, None).unwrap();
        assert_eq!(rows.iter().map(|r| r.get("copy_ordinal").unwrap()).collect::<Vec<_>>(), [&Int(0), &Int(0), &Int(1)]);
        assert_eq!(rows[1].get("module_parked").unwrap(), &Int(1));
    }
}
