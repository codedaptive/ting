// codechi:test rit
//! Longer than its code: each case runs the write on the overlay handle and on a plain index built beside it, compares
//! the two and checks the base file unchanged; the refusal case adds a trigger to the overlay file.

mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, UnresolvedReference};

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, edge_id, named, pair, state};
    use crate::database::test_store::{edge, reference};
    use crate::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
    use crate::{EdgeKey, HideCauses, Store};

    type Ids = fn(&Store) -> Vec<i64>;

    fn causes_of(ids: &[i64], causes: &BTreeSet<OverrideCause>) -> HideCauses<i64> {
        if causes.is_empty() {
            return HideCauses::new();
        }
        ids.iter().map(|&id| (id, causes.clone())).collect()
    }

    #[test]
    fn zit_handle_turns_the_merged_edge_each_layered_id_names_into_references() {
        let rebind = BTreeSet::from([OverrideCause::Name("b".into())]);
        let none = BTreeSet::new();
        let base_hide = vec![EdgeOverride { hidden: EdgeKey::from(&edge("a", "b", EdgeKind::Calls, Some(1))), causes: rebind.clone() }];
        let cases: [(&str, Ids, &BTreeSet<OverrideCause>, Vec<UnresolvedReference>, usize, &[(&str, &str)], Vec<EdgeOverride>); 3] = [
            (
                "a base edge",
                |store| vec![edge_id(store, "a", "b")],
                &rebind,
                vec![reference("a", "b", "a.ts")],
                1,
                &[("a", "b"), ("a", "dup"), ("a", "dup"), ("n", "own")],
                base_hide,
            ),
            (
                "an overlay edge needs no cause",
                |store| vec![edge_id(store, "n", "b")],
                &none,
                vec![reference("n", "b", "n.ts")],
                1,
                &[("a", "dup"), ("a", "dup"), ("n", "b"), ("n", "own")],
                Vec::new(),
            ),
            (
                "a hidden base edge and an unknown id",
                |_| vec![2, 999],
                &rebind,
                Vec::new(),
                0,
                &[("a", "dup"), ("a", "dup"), ("n", "own")],
                Vec::new(),
            ),
        ];
        for (case, ids, causes, references, removed, pending, hidden) in cases {
            let pair = pair("layered-replace-edges");
            let handle_ids = ids(&pair.handle);
            let handle = pair.handle.replace_edges_with_references(&handle_ids, &references, &causes_of(&handle_ids, causes)).unwrap();
            assert_eq!(handle, removed, "{case}: handle");
            let plain_ids = ids(&pair.plain);
            let plain = pair.plain.replace_edges_with_references(&plain_ids, &references, &causes_of(&plain_ids, causes)).unwrap();
            assert_eq!(plain, removed, "{case}: plain");
            assert_eq!(state(&pair.handle).1, named(pending), "{case}: pending");
            let recorded: Vec<EdgeOverride> = LayerFileReads::edge_overrides(&pair.handle)
                .unwrap()
                .into_iter()
                .filter(|entry| !entry.causes.is_empty())
                .collect();
            assert_eq!(recorded, hidden, "{case}: hides");
            assert_eq!(state(&pair.handle), state(&pair.plain), "{case}: handle equals plain");
            assert_base_unchanged(pair, case);
        }
    }

    #[test]
    fn zit_handle_keeps_the_edges_when_a_reference_cannot_be_stored() {
        let pair = pair("layered-replace-edges-refused");
        let overlay = rusqlite::Connection::open(pair.handle.path()).unwrap();
        overlay
            .execute_batch("CREATE TRIGGER refuse_refs BEFORE INSERT ON unresolved_refs BEGIN SELECT RAISE(ABORT, 'refused'); END;")
            .unwrap();
        drop(overlay);
        let before = state(&pair.handle);
        let ids = [edge_id(&pair.handle, "a", "b"), edge_id(&pair.handle, "n", "b")];
        let causes = causes_of(&ids, &BTreeSet::from([OverrideCause::Name("b".into())]));
        assert!(pair.handle.replace_edges_with_references(&ids, &[reference("a", "b", "a.ts")], &causes).is_err());
        assert_eq!(state(&pair.handle), before);
        assert_eq!(before.0.len(), 3);
        assert_base_unchanged(pair, "refused");
    }
}
