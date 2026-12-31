// codechi:test zit
mod integration {
    use crate::database::test_store::seeded;
    use crate::{CatalogReads, Store};

    #[test]
    fn zit_node_catalog_after_pages_in_insertion_order() {
        let (_dir, store) = seeded("layer-catalog");
        let first = <Store as CatalogReads>::node_catalog_after(&store, 0, 2).unwrap();
        assert_eq!(first.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["a1", "a2"]);
        assert_eq!((first[0].name.as_str(), first[0].file_path.as_str()), ("alpha", "a.ts"));
        let rest = <Store as CatalogReads>::node_catalog_after(&store, first[1].row_id, 10).unwrap();
        assert_eq!(rest.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["b1"]);
        assert!(<Store as CatalogReads>::node_catalog_after(&store, rest[0].row_id, 10).unwrap().is_empty());
    }
}
