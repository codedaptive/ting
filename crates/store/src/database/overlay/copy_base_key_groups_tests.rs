// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, ReferenceKind};

    use super::super::copy_base_key_groups::copy_base_key_groups;
    use crate::database::layered::ReferenceReads;
    use crate::database::test_store::{node, reference, writer};
    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::{HideCauses, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_copies_each_sibling_of_a_key_with_its_status_and_leaves_the_merged_view_as_it_was() {
        let (dir, base) = writer("copy-base-key-groups");
        let twin = reference("a", "util.get", "a.ts");
        let refs = [twin.clone(), twin.clone(), reference("a", "util.put", "a.ts")];
        base.write_batch(&StoreBatch { nodes: &[node("a", "alpha", "a.ts", 1)], references: &refs, ..Default::default() }).unwrap();
        let pending = base.pending_references_after(0, 10, None).unwrap();
        assert_eq!(base.park_references(&pending[1..2], &HideCauses::new()).unwrap(), 1);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        let merged_before = ReferenceReads::references_from(&layer, "a", &kinds).unwrap();
        let shadow = layer.write_shadow().unwrap();
        let key = ReferenceKey::from(&twin);
        let causes = BTreeSet::from([OverrideCause::Name("get".into())]);
        let copied = layer
            .overlay
            .write_transaction(|rows| {
                copy_base_key_groups(rows, &*layer.base, &shadow, std::slice::from_ref(&key), &HideCauses::from([(key.clone(), causes.clone())]))
            })
            .unwrap();
        assert_eq!(copied, 2);
        let raw = rusqlite::Connection::open(layer.overlay.path()).unwrap();
        let mut query = raw.prepare("SELECT reference_name, status FROM unresolved_refs ORDER BY id").unwrap();
        let overlay_rows: Vec<(String, String)> =
            query.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(overlay_rows, [("util.get".to_owned(), "pending".to_owned()), ("util.get".to_owned(), "failed".to_owned())]);
        assert_eq!(ReferenceReads::references_from(&layer, "a", &kinds).unwrap(), merged_before);
        let failed = ReferenceReads::failed_references_from_nodes(&layer, &["a"], &kinds).unwrap();
        assert_eq!(failed.iter().map(|r| r.row_id).collect::<Vec<_>>(), [Some(2)]);
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride { hidden: key, causes }]);
    }
}
