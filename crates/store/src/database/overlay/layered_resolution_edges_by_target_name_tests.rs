// codechi:test rit
mod integration {
    use shared::Language;

    use super::super::layered_resolution_reads_fixture_tests::{handle_and_plain, keyed, later, ref_edge, row, Keyed};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, Store, StoreBatch};

    fn read(store: &Store, ceiling: usize, watermark: Option<i64>) -> Vec<Keyed> {
        store.resolution_edges_by_target_name(&["beta", "alpha", "beta"], ceiling, watermark).unwrap().iter().map(keyed).collect()
    }

    /// The watermark is taken on each store after the fixture's changes, then `later` writes `x -> a` and `x -> b`.
    /// The handle's watermark is the overlay's highest edge (its row 2) as a layered id. With ceiling 2 and the
    /// watermark, `alpha` counts `b -> a` and `y -> a` (2, kept, and `x -> a` still returned) and `beta` counts calls
    /// `a -> b`, contains `a -> b` and `n -> b` (3, left out); the heuristic `a -> b` and the hidden `g -> b` never
    /// count. With ceiling 500 and no watermark every edge is returned: name order, then kind, then edge id. Both
    /// stores answer the same list, in the same order.
    #[test]
    fn zit_target_name_read_on_the_handle_counts_and_orders_as_the_plain_store() {
        let (_dir, handle, plain) = handle_and_plain("layered-by-target-name");
        let handle_mark = handle.max_edge_id().unwrap();
        assert_eq!(handle_mark, DEPTH_ONE + 2);
        let plain_mark = plain.max_edge_id().unwrap();
        later(&handle);
        later(&plain);
        let ts = Language::Typescript;
        let alpha = vec![row("b", "a", "calls", "b.ts", ts), row("y", "a", "calls", "y.py", Language::Python), row("x", "a", "calls", "x.ts", ts)];
        let mut everything = alpha.clone();
        everything.extend([
            row("a", "b", "calls", "a.ts", ts),
            row("n", "b", "calls", "n.ts", ts),
            row("x", "b", "calls", "x.ts", ts),
            row("a", "b", "contains", "a.ts", ts),
        ]);
        assert_eq!(read(&handle, 2, Some(handle_mark)), alpha, "handle, watermark");
        assert_eq!(read(&plain, 2, Some(plain_mark)), alpha, "plain, watermark");
        assert_eq!(read(&handle, 2, None), Vec::<Keyed>::new(), "handle, no watermark");
        assert_eq!(read(&plain, 2, None), Vec::<Keyed>::new(), "plain, no watermark");
        assert_eq!(read(&handle, 500, None), everything, "handle, all");
        assert_eq!(read(&plain, 500, None), everything, "plain, all");
        let on_handle = handle.resolution_edges_by_target_name(&["alpha"], 500, None).unwrap();
        let handle_ids: Vec<i64> = on_handle.iter().map(|e| e.edge_id).collect();
        assert_eq!(handle_ids, [3, 5, DEPTH_ONE + 3]);
    }

    /// Targets named `t` in node row order, as one index numbers them: base `t1` (z.ts, row 2) and `t2` (a.ts, row 3),
    /// then `t1` written again under its id (it keeps row 2) and a new `t3` (a.ts, line 9, the next row). By file and
    /// line the order would be t2, t3, t1; both stores answer t1, t2, t3.
    #[test]
    fn zit_target_name_read_on_the_handle_orders_targets_by_node_row() {
        let (dir, base) = writer("layered-by-target-name-row-order");
        let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
        let nodes = [node("s", "s", "s.ts", 1), node("t1", "t", "z.ts", 1), node("t2", "t", "a.ts", 1)];
        let edges = [ref_edge("s", "t1", "t", 1), ref_edge("s", "t2", "t", 2)];
        let files = [file("s.ts", "s"), file("z.ts", "z"), file("a.ts", "a")];
        let base_batch = StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() };
        base.write_batch(&base_batch).unwrap();
        plain.write_batch(&base_batch).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let nodes = [node("t1", "t", "z.ts", 4), node("t3", "t", "a.ts", 9)];
        let edges = [ref_edge("s", "t3", "t", 3)];
        let change = StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() };
        handle.write_batch(&change).unwrap();
        plain.write_batch(&change).unwrap();
        let ts = Language::Typescript;
        let expected = vec![row("s", "t1", "calls", "s.ts", ts), row("s", "t2", "calls", "s.ts", ts), row("s", "t3", "calls", "s.ts", ts)];
        for (label, store) in [("handle", &handle), ("plain", &plain)] {
            let found: Vec<Keyed> = store.resolution_edges_by_target_name(&["t"], 500, None).unwrap().iter().map(keyed).collect();
            assert_eq!(found, expected, "{label}");
        }
    }
}
