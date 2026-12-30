// codechi:test zit
mod integration {
    use std::collections::{BTreeSet, HashMap};

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{node, reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, StoreBatch};

    #[test]
    fn zit_pages_pending_copies_in_base_order() {
        let (dir, base) = writer("pending-copy-pages");
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let mut refs = [
            reference("a", "first", "a.ts"),
            reference("b", "lib", "b.ts"),
            reference("a", "resolved", "a.ts"),
            reference("a", "parked", "a.ts"),
            reference("a", "next", "a.ts"),
            reference("b", "last", "b.ts"),
        ];
        refs[1].reference_kind = shared::ReferenceKind::Edge(EdgeKind::Imports);
        base.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        let keys: Vec<_> = refs.iter().map(ReferenceKey::from).collect();
        base.park_references_by_key(&keys, &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        for name in ["last", "next", "parked", "resolved", "lib", "first"] {
            assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&[name])).unwrap(), 1);
        }
        refs[3].row_id = Some(4);
        assert_eq!(layer.layered_park_references(&refs[3..4], &HideCauses::from([(4, BTreeSet::from([OverrideCause::Name("parked".into())]))])).unwrap(), 1);
        assert_eq!(layer.layered_delete_references_by_row_id(&[3], &HideCauses::from([(3, BTreeSet::from([OverrideCause::Name("resolved".into())]))])).unwrap(), 1);
        let shadow = layer.shadowed_reads().unwrap();
        for (after, upper, limit, prerequisites, file, expected) in [
            (1, Some(5), 10, None, None, vec![2, 5]),
            (0, Some(5), 2, None, None, vec![1, 2]),
            (0, None, 2, None, Some("b.ts"), vec![2, 6]),
            (0, None, 10, Some(true), None, vec![2]),
            (0, None, 10, Some(false), None, vec![1, 5, 6]),
            (2, Some(4), 10, None, None, vec![]),
        ] {
            let rows = layer.pending_in_place(&shadow, after, upper, limit, prerequisites, |row| {
                file.map_or(true, |path| row.file_path.as_deref() == Some(path))
            }).unwrap();
            assert_eq!(rows.iter().map(|r| r.row_id.unwrap()).collect::<Vec<_>>(), expected,
                "{after} {upper:?} {limit} {prerequisites:?} {file:?}");
        }
    }

    #[test]
    fn zit_only_mapped_pending_copies_answer_at_base_ids() {
        let f = fixture("pending-copy-filter");
        for (pairs, expected) in [
            (HashMap::new(), vec![]),
            (HashMap::from([(2, 42)]), vec![]),
            (HashMap::from([(1, 17), (2, 42)]), vec![Some(17)]),
        ] {
            let shadow = f.layer.unpinned_shadow().unwrap().with_in_place(pairs);
            let rows = f.layer.pending_in_place(&shadow, 0, None, 10, None, |_| true).unwrap();
            assert_eq!(rows.iter().map(|r| r.row_id).collect::<Vec<_>>(), expected, "{:?}", shadow.in_place);
        }
    }

    #[test]
    fn zit_a_requeued_base_row_answers_pending_at_its_base_id_and_a_parked_one_not_at_all() {
        let (dir, base) = writer("pending-in-place");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        let call = reference("a", "util.get", "a.ts");
        let mut import = reference("a", "lib", "a.ts");
        import.reference_kind = shared::ReferenceKind::Edge(EdgeKind::Imports);
        let parked = reference("a", "util.put", "a.ts");
        let refs = [call.clone(), import.clone(), parked.clone()];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        let keys: Vec<ReferenceKey> = refs.iter().map(ReferenceKey::from).collect();
        base.park_references_by_key(&keys, &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&["get", "lib"])).unwrap(), 2);
        let shadow = layer.shadowed_reads().unwrap();
        let every = layer.pending_in_place(&shadow, 0, None, 10, None, |_| true).unwrap();
        assert_eq!(every.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(), [(Some(1), "util.get"), (Some(2), "lib")]);
        let prerequisites = layer.pending_in_place(&shadow, 0, None, 10, Some(true), |_| true).unwrap();
        assert_eq!(prerequisites.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["lib"]);
        let merged = layer.pending_references_after(0, 10, None).unwrap();
        assert_eq!(merged.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(), [(Some(1), "util.get"), (Some(2), "lib")]);
    }
}
