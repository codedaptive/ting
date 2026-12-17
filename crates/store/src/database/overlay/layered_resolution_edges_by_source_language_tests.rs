// codechi:test rit
//! Longer than its code: each language's read on the overlay handle is compared with a plain store's, and a three-deep
//! stack is written layer by layer, beside a plain store, to check ids at each depth.

mod integration {
    use shared::{EdgeKind, Language};

    use super::super::layered_resolution_reads_fixture_tests::{handle_and_plain, ids, keyed_set, ref_edge, row};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::{FileWrites, LayeredStore, Store, StoreBatch};

    /// Per language, on the handle and the plain store alike: the edges out of the merged view's nodes of that
    /// language, `contains` and heuristic edges left out, the tombstoned g.ts's `g -> b` and `b -> g` hidden, and the
    /// overlay's `b -> n`, out of a base node, found. On the handle base ids are kept and overlay ids are
    /// `(1 << 40) | local`.
    #[test]
    fn zit_source_language_read_on_the_handle_equals_the_plain_store() {
        let (_dir, handle, plain) = handle_and_plain("layered-by-source-language");
        let ts = Language::Typescript;
        let cases = [
            (
                ts,
                vec![
                    row("a", "b", "calls", "a.ts", ts),
                    row("b", "a", "calls", "b.ts", ts),
                    row("b", "n", "calls", "b.ts", ts),
                    row("n", "b", "calls", "n.ts", ts),
                ],
                vec![
                    (1, "a".to_owned(), "b".to_owned()),
                    (3, "b".into(), "a".into()),
                    (DEPTH_ONE + 1, "n".into(), "b".into()),
                    (DEPTH_ONE + 2, "b".into(), "n".into()),
                ],
            ),
            (Language::Python, vec![row("y", "a", "calls", "y.py", Language::Python)], vec![(5, "y".into(), "a".into())]),
            (Language::Rust, vec![], vec![]),
        ];
        for (language, expected, handle_ids) in cases {
            let on_handle = handle.resolution_edges_by_source_language(language).unwrap();
            assert_eq!(keyed_set(&on_handle), expected, "handle, {language:?}");
            assert_eq!(keyed_set(&plain.resolution_edges_by_source_language(language).unwrap()), expected, "plain, {language:?}");
            assert_eq!(ids(&on_handle), handle_ids, "handle ids, {language:?}");
        }
    }

    /// A base (`a`, `b`, calls `a -> b` line 1), a middle overlay (`m`, calls `m -> b` line 2 and `b -> m` line 3)
    /// and a top handle (`t`, calls `t -> m` line 4 and `b -> t` line 5): every layer's edges answer, middle rows at
    /// depth 1 and top rows at depth 2, as a plain store with the same writes answers them.
    #[test]
    fn zit_source_language_read_on_a_three_deep_handle_answers_every_layer() {
        let (dir, base) = writer("layered-by-source-language-three-deep");
        let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
        let base_batch = StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)],
            files: &[file("a.ts", "a"), file("b.ts", "b")],
            edges: &[edge("a", "b", EdgeKind::Calls, Some(1))],
            ..Default::default()
        };
        base.write_batch(&base_batch).unwrap();
        plain.write_batch(&base_batch).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_edges = [ref_edge("m", "b", "beta", 2), ref_edge("b", "m", "mid", 3)];
        let middle_batch =
            StoreBatch { nodes: &[node("m", "mid", "m.ts", 1)], files: &[file("m.ts", "m")], edges: &middle_edges, ..Default::default() };
        FileWrites::write_batch(&middle, &middle_batch).unwrap();
        plain.write_batch(&middle_batch).unwrap();
        let handle = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap().into_store();
        let top_edges = [ref_edge("t", "m", "mid", 4), ref_edge("b", "t", "top", 5)];
        let top_batch = StoreBatch { nodes: &[node("t", "top", "t.ts", 1)], files: &[file("t.ts", "t")], edges: &top_edges, ..Default::default() };
        handle.write_batch(&top_batch).unwrap();
        plain.write_batch(&top_batch).unwrap();
        let ts = Language::Typescript;
        let expected = vec![
            row("a", "b", "calls", "a.ts", ts),
            row("b", "m", "calls", "b.ts", ts),
            row("b", "t", "calls", "b.ts", ts),
            row("m", "b", "calls", "m.ts", ts),
            row("t", "m", "calls", "t.ts", ts),
        ];
        let on_handle = handle.resolution_edges_by_source_language(ts).unwrap();
        assert_eq!(keyed_set(&on_handle), expected);
        assert_eq!(keyed_set(&plain.resolution_edges_by_source_language(ts).unwrap()), expected);
        let depth_two = 2 * DEPTH_ONE;
        let handle_ids = vec![
            (1, "a".to_owned(), "b".to_owned()),
            (DEPTH_ONE + 1, "m".into(), "b".into()),
            (DEPTH_ONE + 2, "b".into(), "m".into()),
            (depth_two + 1, "t".into(), "m".into()),
            (depth_two + 2, "b".into(), "t".into()),
        ];
        assert_eq!(ids(&on_handle), handle_ids);
    }
}
