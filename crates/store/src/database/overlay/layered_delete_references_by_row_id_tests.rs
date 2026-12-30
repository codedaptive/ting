// codechi:test rit

mod integration {
    use std::collections::BTreeSet;

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, hidden_reference_id, named, pair, reference_ids, state};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use shared::{EdgeKind, ReferenceKind};

    use crate::database::test_store::{node, reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::{HideCauses, LayeredStore, Store, StoreBatch};

    type Ids = fn(&Store) -> Vec<i64>;

    fn cause(name: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(name.into())])
    }

    fn every(ids: &[i64]) -> HideCauses<i64> {
        ids.iter().map(|&id| (id, cause("delete"))).collect()
    }

    #[test]
    fn zit_handle_deletes_the_row_each_layered_id_names() {
        let cases: [(&str, Ids, usize, &[(&str, &str)], &[(&str, &str)]); 5] = [
            ("a base row with an identical sibling", |store| vec![reference_ids(store, "a")[0]], 1, &[("a", "dup"), ("n", "own")], &[("a", "solo")]),
            ("an in-place row", |store| vec![reference_ids(store, "a")[2]], 1, &[("a", "dup"), ("a", "dup"), ("n", "own")], &[]),
            ("an overlay row", |store| vec![reference_ids(store, "n")[0]], 1, &[("a", "dup"), ("a", "dup")], &[("a", "solo")]),
            ("a hidden row and unknown ids", |store| vec![hidden_reference_id(store), 999, DEPTH_ONE + 9], 0, &[("a", "dup"), ("a", "dup"), ("n", "own")], &[("a", "solo")]),
            ("a repeated id", |store| vec![reference_ids(store, "a")[1]; 2], 1, &[("a", "dup"), ("n", "own")], &[("a", "solo")]),
        ];
        for (case, ids, removed, pending, failed) in cases {
            let pair = pair("layered-delete-references");
            let picked = ids(&pair.handle);
            assert_eq!(pair.handle.delete_references_by_row_id(&picked, &every(&picked)).unwrap(), removed, "{case}: handle");
            assert_eq!(pair.plain.delete_references_by_row_id(&ids(&pair.plain), &HideCauses::new()).unwrap(), removed, "{case}: plain");
            let (_, now_pending, now_failed) = state(&pair.handle);
            assert_eq!((now_pending, now_failed), (named(pending), named(failed)), "{case}: references");
            assert_eq!(state(&pair.handle), state(&pair.plain), "{case}: handle equals plain");
            assert_base_unchanged(pair, case);
        }
    }

    #[test]
    fn zit_handle_a_row_written_where_a_deleted_copy_was_keeps_its_own_id() {
        let (dir, base) = writer("layered-delete-copy-then-write");
        let row = reference("a", "dup", "a.ts");
        base.write_batch(&StoreBatch { nodes: &[node("a", "a", "a.ts", 1)], references: &[row.clone()], ..Default::default() }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(handle.delete_references_by_row_id(&[1], &every(&[1])).unwrap(), 1);
        handle.write_batch(&StoreBatch { references: &[row], ..Default::default() }).unwrap();
        let ids = |rows: Vec<shared::UnresolvedReference>| rows.into_iter().map(|r| r.row_id).collect::<Vec<_>>();
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        assert_eq!(ids(handle.references_from("a", &kinds).unwrap()), [Some(DEPTH_ONE + 1)]);
        assert_eq!(ids(handle.pending_references_after(0, 10, None).unwrap()), [Some(DEPTH_ONE + 1)]);
    }
}
