use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_shared_node_reads_reuse_the_owned_memo", || {
        use std::sync::Arc;

        let t = project();
        let extra = [ts("base-b", NodeKind::Class, "Base", "src/b.ts", 3)];
        t.store
            .write_batch(&StoreBatch {
                nodes: &extra,
                ..StoreBatch::default()
            })
            .expect("write");

        for (by_name, key, method, read, expected) in [
            (
                true,
                "Base",
                "get_nodes_by_name",
                "nodes_by_name",
                &["base", "base-b"][..],
            ),
            (
                false,
                "src/b.ts",
                "get_nodes_in_file",
                "nodes_by_file",
                &["helper", "base-b", "child"][..],
            ),
        ] {
            let shared = |ctx: &StoreContext<'_>| -> Arc<[Node]> {
                if by_name {
                    ctx.shared_nodes_by_name(key)
                } else {
                    ctx.shared_nodes_in_file(key)
                }
            };
            let owned = |ctx: &StoreContext<'_>| {
                if by_name {
                    ctx.get_nodes_by_name(key)
                } else {
                    ctx.get_nodes_in_file(key)
                }
            };
            let warm = StoreContext::new(&t.store, t.root());
            let first = shared(&warm);
            assert_eq!(
                first.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
                expected,
                "{method}"
            );
            let profile = warm.profile();
            assert_eq!(profile.reads[read].calls, 1, "{method} first shared read");
            assert_eq!(
                profile.methods[method].memo_hits, 0,
                "{method} first shared read"
            );

            let second = shared(&warm);
            assert!(Arc::ptr_eq(&first, &second), "{method} allocation");
            let profile = warm.profile();
            assert_eq!(profile.reads[read].calls, 1, "{method} second shared read");
            assert_eq!(
                profile.methods[method].memo_hits, 1,
                "{method} second shared read"
            );

            assert_eq!(
                owned(&warm).as_slice(),
                first.as_ref(),
                "{method} owned answer"
            );
            let profile = warm.profile();
            assert_eq!(profile.reads[read].calls, 1, "{method} owned read");
            assert_eq!(profile.methods[method].memo_hits, 2, "{method} owned read");

            let cold = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
            for calls in 1..=2 {
                let answer = shared(&cold);
                assert_eq!(answer.as_ref(), first.as_ref(), "{method} uncached answer");
                let profile = cold.profile();
                assert_eq!(
                    profile.reads[read].calls, calls,
                    "{method} uncached shared read"
                );
                assert_eq!(
                    profile.methods[method].memo_hits, 0,
                    "{method} uncached shared read"
                );
            }
            assert_eq!(
                owned(&cold).as_slice(),
                first.as_ref(),
                "{method} uncached owned answer"
            );
            let profile = cold.profile();
            assert_eq!(profile.reads[read].calls, 3, "{method} uncached owned read");
            assert_eq!(profile.methods[method].memo_hits, 0, "{method} uncached owned read");
        }
    }),
    ("rit_graph_reads_come_from_the_store", || {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ids(ctx.get_nodes_in_file("src/b.ts")), ["helper", "child"]);
        assert_eq!(ids(ctx.get_nodes_by_name("Base")), ["base"]);
        assert_eq!(
            ids(ctx.get_nodes_by_qualified_name("src/a.ts::Shape")),
            ["iface"]
        );
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        assert_eq!(
            ctx.get_node_by_id("child").map(|n| n.name),
            Some("Child".into())
        );
        assert_eq!(ctx.get_node_by_id("ghost"), None);
        assert_eq!(ctx.get_all_files(), ["src/a.ts", "src/b.ts"]);
        assert!(ctx.is_indexed_file("src/a.ts"));
        assert!(!ctx.is_indexed_file("tsconfig.json"));
        assert!(ctx.errors.take().is_none());
    }),
    ("zit_nodes_by_lower_name_match_any_spelling_from_one_memo_entry", || {
        let t = project();
        let extra = [ts("price", NodeKind::Function, "FormatPrice", "src/a.ts", 4)];
        t.store
            .write_batch(&StoreBatch {
                nodes: &extra,
                ..StoreBatch::default()
            })
            .expect("write");
        let ctx = StoreContext::new(&t.store, t.root());
        for (name, expected, reads, hits) in [
            ("formatprice", &["price"][..], 1, 0),
            ("FORMATPRICE", &["price"][..], 1, 1),
            ("formatPrices", &[][..], 2, 1),
        ] {
            let found: Vec<String> = ctx.shared_nodes_by_lower_name(name).iter().map(|n| n.id.clone()).collect();
            assert_eq!(found, expected, "{name}");
            let profile = ctx.profile();
            assert_eq!(profile.reads["nodes_by_lower_name"].calls, reads, "{name} reads");
            assert_eq!(profile.methods["get_nodes_by_lower_name"].memo_hits, hits, "{name} memo hits");
        }
        assert!(ctx.errors.take().is_none());
    }),
];
