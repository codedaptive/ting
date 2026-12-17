// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::CatalogReads;

    #[test]
    fn zit_catalog_pages_preserve_base_ids_and_encode_overlay_ids() {
        let f = fixture("merged-catalog-pages");
        let base = f.layer.base.node_catalog_after(0, 100).unwrap();
        let mut after = 0;
        let mut rows = Vec::new();
        loop {
            let page = f.layer.node_catalog_after(after, 1).unwrap();
            if page.is_empty() { break; }
            assert_eq!(page.len(), 1);
            assert!(page[0].row_id > after);
            after = page[0].row_id;
            rows.extend(page);
        }
        assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b1", "b2", "new-a"]);
        for row in &rows[..2] {
            assert_eq!(row.row_id, base.iter().find(|b| b.id == row.id).unwrap().row_id);
        }
        assert!(rows[2].row_id >= (1_i64 << 40));
        let mut expected = f.oracle.node_catalog_after(0, 100).unwrap();
        for row in &mut rows { row.row_id = 0; }
        for row in &mut expected { row.row_id = 0; }
        assert_eq!(rows, expected);
    }
}
