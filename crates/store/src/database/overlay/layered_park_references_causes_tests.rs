// codechi:test zit

mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

    use super::super::layered_row_id_writes_fixture_tests::{check_copy_causes, pair, state};
    use crate::database::test_store::reference;
    use crate::layer_file::{LayerFileReads, OverrideCause};
    use crate::{HideCauses, ReferenceKey, Store, StoreError};

    type Write = fn(&Store) -> (Vec<UnresolvedReference>, HideCauses<i64>);

    fn from(store: &Store, from: &str) -> Vec<UnresolvedReference> {
        store.references_from(from, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap()
    }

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
    fn zit_parking_a_copy_adds_its_causes() {
        check_copy_causes("park-copy", |store, row, causes| store.park_references(&[row], causes).unwrap());
    }

    #[test]
    fn zit_handle_hides_each_base_group_with_the_causes_of_its_ids() {
        let cases: [(&str, Write, Option<usize>, Vec<BTreeSet<OverrideCause>>); 3] = [
            (
                "the ids of one group union their causes",
                |store| {
                    let rows = from(store, "a");
                    let causes = HideCauses::from([(rows[0].row_id.unwrap(), cause("x")), (rows[1].row_id.unwrap(), cause("y"))]);
                    (rows[..2].to_vec(), causes)
                },
                Some(2),
                vec![BTreeSet::from([OverrideCause::Name("x".into()), OverrideCause::Name("y".into())])],
            ),
            ("an own row needs no entry", |store| (vec![from(store, "n")[0].clone()], HideCauses::new()), Some(1), vec![]),
            ("a base row with no entry is refused", |store| (vec![from(store, "a")[0].clone()], HideCauses::new()), None, vec![]),
        ];
        for (case, write, expected, dup) in cases {
            let pair = pair("layered-park-causes");
            let (references, causes) = write(&pair.handle);
            let before = (state(&pair.handle), overlay_rows(&pair.handle));
            let result = pair.handle.park_references(&references, &causes);
            match expected {
                Some(parked) => assert_eq!(result.unwrap(), parked, "{case}"),
                None => {
                    assert!(matches!(result, Err(StoreError::HideWithoutCause { .. })), "{case}");
                    assert_eq!((state(&pair.handle), overlay_rows(&pair.handle)), before, "{case}: nothing written");
                }
            }
            assert_eq!(dup_causes(&pair.handle), dup, "{case}");
        }
    }
}
