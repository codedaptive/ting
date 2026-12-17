// codechi:test rit
mod integration {
    use shared::Language;

    use super::super::layered_resolution_reads_fixture_tests::{handle_and_plain, keyed, row, Keyed};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::Store;

    fn read(store: &Store, names: &[&str]) -> Vec<(Keyed, String)> {
        let mut rows: Vec<_> =
            store.resolution_edges_through("b.ts", names).unwrap().iter().map(|(e, target)| (keyed(e), target.clone())).collect();
        rows.sort();
        rows
    }

    /// The edges out of b.ts's nodes whose `refName` is one of the names: `b -> a` (`alpha`) and the overlay's
    /// `b -> n` (`nu`), each with its target's file; `b -> g` (`gamma`) goes with the tombstoned g.ts. On the handle
    /// `b -> a` keeps its base id 3 and `b -> n` is the overlay's row 2.
    #[test]
    fn zit_through_read_on_the_handle_equals_the_plain_store() {
        let (_dir, handle, plain) = handle_and_plain("layered-through");
        let ts = Language::Typescript;
        let both = vec![(row("b", "a", "calls", "b.ts", ts), "a.ts".to_owned()), (row("b", "n", "calls", "b.ts", ts), "n.ts".to_owned())];
        let cases: [(&[&str], Vec<(Keyed, String)>); 3] =
            [(&["alpha", "nu", "gamma"], both), (&["nu"], vec![(row("b", "n", "calls", "b.ts", ts), "n.ts".to_owned())]), (&[], vec![])];
        for (names, expected) in cases {
            assert_eq!(read(&handle, names), expected, "handle, {names:?}");
            assert_eq!(read(&plain, names), expected, "plain, {names:?}");
        }
        let mut handle_ids: Vec<i64> =
            handle.resolution_edges_through("b.ts", &["alpha", "nu"]).unwrap().iter().map(|(e, _)| e.edge_id).collect();
        handle_ids.sort();
        assert_eq!(handle_ids, [3, DEPTH_ONE + 2]);
    }
}
