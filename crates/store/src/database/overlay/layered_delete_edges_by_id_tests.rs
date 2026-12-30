// codechi:test zit
//! Longer than its code: each case runs the write on the overlay handle and on a plain index built beside it, compares
//! the two and checks the base file unchanged.

mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, edge_id, pair, state};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::database::test_store::edge;
    use crate::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
    use crate::{EdgeKey, HideCauses, Store};

    type Ids = fn(&Store) -> Vec<i64>;

    #[test]
    fn zit_handle_deletes_the_merged_edge_each_layered_id_names() {
        let by_id = BTreeSet::from([OverrideCause::Name("by-id".into())]);
        let base_hide = vec![EdgeOverride { hidden: EdgeKey::from(&edge("a", "b", EdgeKind::Calls, Some(1))), causes: by_id.clone() }];
        let cases: [(&str, Ids, bool, usize, &[(&str, &str)], Vec<EdgeOverride>); 4] = [
            ("a base edge", |store| vec![edge_id(store, "a", "b")], true, 1, &[("b", "a"), ("n", "b")], base_hide.clone()),
            ("an overlay edge needs no cause", |store| vec![edge_id(store, "n", "b")], false, 1, &[("a", "b"), ("b", "a")], Vec::new()),
            ("a repeated id", |store| vec![edge_id(store, "a", "b"); 2], true, 1, &[("b", "a"), ("n", "b")], base_hide),
            ("a hidden base edge and unknown ids", |_| vec![2, 999, DEPTH_ONE + 9], true, 0, &[("a", "b"), ("b", "a"), ("n", "b")], Vec::new()),
        ];
        for (case, ids, with_causes, removed, left, hidden) in cases {
            let pair = pair("layered-delete-edges-by-id");
            let causes_for = |ids: &[i64]| -> HideCauses<i64> {
                if !with_causes {
                    return HideCauses::new();
                }
                ids.iter().map(|&id| (id, by_id.clone())).collect()
            };
            let handle_ids = ids(&pair.handle);
            let plain_ids = ids(&pair.plain);
            assert_eq!(pair.handle.delete_edges_by_id(&handle_ids, &causes_for(&handle_ids)).unwrap(), removed, "{case}: handle");
            assert_eq!(pair.plain.delete_edges_by_id(&plain_ids, &causes_for(&plain_ids)).unwrap(), removed, "{case}: plain");
            let shown: Vec<(String, String)> =
                state(&pair.handle).0.into_iter().map(|(source, target, ..)| (source, target)).collect();
            let left: Vec<(String, String)> = left.iter().map(|(s, t)| ((*s).to_owned(), (*t).to_owned())).collect();
            assert_eq!(shown, left, "{case}: edges left");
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
    fn zit_a_second_delete_of_a_hidden_base_id_adds_its_causes() {
        let pair = pair("layered-delete-edges-by-id-again");
        let id = edge_id(&pair.handle, "a", "b");
        let name = |text: &str| OverrideCause::Name(text.into());
        for (cause, removed) in [("a", 1), ("b", 0)] {
            let causes = HideCauses::from([(id, BTreeSet::from([name(cause)]))]);
            assert_eq!(pair.handle.delete_edges_by_id(&[id], &causes).unwrap(), removed, "cause {cause}");
        }
        let hidden = EdgeKey::from(&edge("a", "b", EdgeKind::Calls, Some(1)));
        let recorded = LayerFileReads::edge_overrides(&pair.handle).unwrap();
        assert_eq!(recorded, [EdgeOverride { hidden, causes: BTreeSet::from([name("a"), name("b")]) }]);
        assert_base_unchanged(pair, "a second delete");
    }
}
