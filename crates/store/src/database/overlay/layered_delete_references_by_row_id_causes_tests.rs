// codechi:test zit

mod integration {
    use std::collections::BTreeSet;

    use super::super::layered_row_id_writes_fixture_tests::{check_copy_causes, pair, reference_ids, state};

    use crate::database::test_store::{node, reference, writer};
    use crate::layer_file::{LayerFileReads, OverrideCause};
    use crate::{HideCauses, LayeredStore, ReferenceKey, Store, StoreBatch, StoreError};

    type Write = fn(&Store) -> (Vec<i64>, HideCauses<i64>);

    fn cause(name: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(name.into())])
    }

    fn dup_causes(store: &Store) -> Vec<BTreeSet<OverrideCause>> {
        let dup = ReferenceKey::from(&reference("a", "dup", "a.ts"));
        let overrides = LayerFileReads::reference_overrides(store).unwrap();
        overrides.into_iter().filter(|entry| entry.hidden == dup).map(|entry| entry.causes).collect()
    }

    fn overlay_rows(store: &Store) -> i64 {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        raw.query_row("SELECT count(*) FROM unresolved_refs", [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn zit_deleting_a_copy_adds_its_causes() {
        check_copy_causes("delete-copy", |store, row, causes| {
            store.delete_references_by_row_id(&[row.row_id.unwrap()], causes).unwrap()
        });
    }

    #[test]
    fn zit_deleting_an_own_or_stale_base_id_adds_causes_to_the_hidden_key() {
        for (case, first, second, removed) in [("own", "c1", "c2", 1), ("stale base", "a", "b", 0)] {
            let (dir, base) = writer("delete-hidden-key");
            let row = reference("a", "dup", "a.ts");
            base.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 1)],
                references: std::slice::from_ref(&row),
                ..Default::default()
            }).unwrap();
            let store = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            let id = if case == "own" {
                let key = ReferenceKey::from(&row);
                let causes = HideCauses::from([(key.clone(), cause(first))]);
                assert_eq!(store.park_references_by_key(&[key], &causes).unwrap(), 1);
                store.write_batch(&StoreBatch { references: &[row], ..Default::default() }).unwrap();
                store.pending_references_after(0, 1, None).unwrap()[0].row_id.unwrap()
            } else {
                let id = reference_ids(&store, "a")[0];
                let causes = HideCauses::from([(id, cause(first))]);
                assert_eq!(store.delete_references_by_row_id(&[id], &causes).unwrap(), 1);
                assert_eq!(overlay_rows(&store), 0);
                id
            };
            let causes = HideCauses::from([(id, cause(second))]);
            assert_eq!(store.delete_references_by_row_id(&[id], &causes).unwrap(), removed, "{case}");
            let expected = BTreeSet::from([OverrideCause::Name(first.into()), OverrideCause::Name(second.into())]);
            assert_eq!(dup_causes(&store), [expected], "{case}");
        }
    }

    #[test]
    fn zit_handle_hides_each_base_group_with_the_causes_of_its_ids() {
        let cases: [(&str, Write, Option<usize>, Vec<BTreeSet<OverrideCause>>); 3] = [
            (
                "the ids of one group union their causes",
                |store| {
                    let ids = reference_ids(store, "a");
                    (ids[..2].to_vec(), HideCauses::from([(ids[0], cause("x")), (ids[1], cause("y"))]))
                },
                Some(2),
                vec![BTreeSet::from([OverrideCause::Name("x".into()), OverrideCause::Name("y".into())])],
            ),
            ("an own row needs no entry", |store| (vec![reference_ids(store, "n")[0]], HideCauses::new()), Some(1), vec![]),
            ("a base row with no entry is refused", |store| (vec![reference_ids(store, "a")[0]], HideCauses::new()), None, vec![]),
        ];
        for (case, write, expected, dup) in cases {
            let pair = pair("layered-delete-causes");
            let (ids, causes) = write(&pair.handle);
            let before = (state(&pair.handle), overlay_rows(&pair.handle));
            let result = pair.handle.delete_references_by_row_id(&ids, &causes);
            match expected {
                Some(removed) => assert_eq!(result.unwrap(), removed, "{case}"),
                None => {
                    assert!(matches!(result, Err(StoreError::HideWithoutCause { .. })), "{case}");
                    assert_eq!((state(&pair.handle), overlay_rows(&pair.handle)), before, "{case}: nothing written");
                }
            }
            assert_eq!(dup_causes(&pair.handle), dup, "{case}");
        }
    }
}
