// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, ReferenceKind};

    use super::super::copy_base_references::copy_base_references;
    use crate::database::test_store::{reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_copies_are_parked_or_pending_as_asked_record_their_ordinal_and_hide_their_keys() {
        let (dir, base) = writer("copy-base-references");
        let refs = [reference("a", "util.parked", "a.ts"), reference("a", "util.pending", "a.ts"), reference("a", "util.pending", "a.ts")];
        base.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let base_rows = layer.base.references_from("a", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        let written = layer.overlay.write_transaction(|rows| {
            copy_base_references(
                rows,
                &base_rows,
                |reference| reference.reference_name == "util.parked",
                |key| BTreeSet::from([OverrideCause::Name(key.reference_name.clone())]),
            )
        });
        assert_eq!(written.unwrap(), 3);
        let copied = layer.overlay.references_from("a", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(copied.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["util.parked", "util.pending", "util.pending"]);
        let pending = layer.overlay.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["util.pending", "util.pending"]);
        let overrides = layer.overlay.rows().query_projected("reference_overrides", &["reference_name"], None, &[], None, None);
        assert_eq!(overrides.unwrap().len(), 2);
        let raw = rusqlite::Connection::open(layer.overlay.path()).unwrap();
        let mut query = raw.prepare("SELECT copy_ordinal FROM unresolved_refs ORDER BY id").unwrap();
        let ordinals: Vec<i64> = query.query_map([], |row| row.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(ordinals, [0, 0, 1]);
        let shadow = layer.shadowed_reads().unwrap();
        assert!(base_rows.iter().all(|reference| shadow.hides_reference(reference)));
    }
}
