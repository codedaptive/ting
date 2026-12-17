// codechi:test rit
//! Longer than its code: each case runs the write on the overlay handle and on a plain index built beside it, compares
//! the two and checks the base file unchanged.

mod integration {
    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, hidden_reference_id, named, pair, state};
    use crate::database::test_store::reference;
    use crate::Store;

    type Picks = fn(&Store) -> Vec<UnresolvedReference>;

    /// The references from `from` as `store` hands them out, row ids set.
    fn from(store: &Store, from: &str) -> Vec<UnresolvedReference> {
        store.references_from(from, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap()
    }

    fn numbered(name: &str, row_id: Option<i64>) -> UnresolvedReference {
        UnresolvedReference { row_id, ..reference("g", name, "g.ts") }
    }

    #[test]
    fn zit_handle_parks_the_row_each_layered_id_names() {
        let cases: [(&str, Picks, usize, &[(&str, &str)], &[(&str, &str)]); 5] = [
            (
                "a base row with an identical sibling",
                |store| vec![from(store, "a")[0].clone()],
                1,
                &[("a", "dup"), ("a", "solo")],
                &[("a", "dup"), ("n", "own")],
            ),
            ("an in-place row", |store| vec![from(store, "a")[2].clone()], 1, &[("a", "solo")], &[("a", "dup"), ("a", "dup"), ("n", "own")]),
            ("an overlay row", |store| vec![from(store, "n")[0].clone()], 1, &[("a", "solo"), ("n", "own")], &[("a", "dup"), ("a", "dup")]),
            (
                "a hidden row, an unknown id and no id",
                |store| {
                    let hidden = Some(hidden_reference_id(store));
                    vec![numbered("gone", hidden), numbered("gone", Some(999)), numbered("gone", None)]
                },
                0,
                &[("a", "solo")],
                &[("a", "dup"), ("a", "dup"), ("n", "own")],
            ),
            ("a repeated id", |store| vec![from(store, "a")[1].clone(); 2], 2, &[("a", "dup"), ("a", "solo")], &[("a", "dup"), ("n", "own")]),
        ];
        for (case, picks, parked, failed, pending) in cases {
            let pair = pair("layered-park-references");
            assert_eq!(pair.handle.park_references(&picks(&pair.handle)).unwrap(), parked, "{case}: handle");
            assert_eq!(pair.plain.park_references(&picks(&pair.plain)).unwrap(), parked, "{case}: plain");
            let (_, now_pending, now_failed) = state(&pair.handle);
            assert_eq!((now_failed, now_pending), (named(failed), named(pending)), "{case}: references");
            assert_eq!(state(&pair.handle), state(&pair.plain), "{case}: handle equals plain");
            assert_base_unchanged(pair, case);
        }
    }

    #[test]
    fn zit_handle_parks_a_copied_sibling_by_the_same_id_in_a_later_call() {
        let pair = pair("layered-park-sibling-later");
        for store in [&pair.handle, &pair.plain] {
            assert_eq!(store.park_references(&[from(store, "a")[0].clone()]).unwrap(), 1);
            assert_eq!(store.park_references(&[from(store, "a")[1].clone()]).unwrap(), 1);
        }
        assert_eq!(from(&pair.handle, "a").iter().map(|r| r.row_id.unwrap()).collect::<Vec<_>>(), [1, 2, 3]);
        let (_, pending, failed) = state(&pair.handle);
        assert_eq!((failed, pending), (named(&[("a", "dup"), ("a", "dup"), ("a", "solo")]), named(&[("n", "own")])));
        assert_eq!(state(&pair.handle), state(&pair.plain));
        assert_base_unchanged(pair, "later call");
    }
}
