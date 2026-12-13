use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_supertype_nodes_are_the_targets_of_extends_and_implements_edges", || {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ids(ctx.get_supertype_nodes("child")), ["base", "iface"]);
        assert!(ctx.get_supertype_nodes("base").is_empty());
    }),
    ("rit_unresolved_supertype_names_are_the_nodes_stored_supertype_references", || {
        let t = project();
        let references = [
            stored_reference("child", "Zeta", EdgeKind::Implements),
            stored_reference("child", "Alpha", EdgeKind::Extends),
            stored_reference("child", "Alpha", EdgeKind::Implements),
            stored_reference("child", "helper", EdgeKind::Calls),
            stored_reference("base", "Other", EdgeKind::Extends),
        ];
        t.store
            .write_batch(&StoreBatch {
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(
            ctx.get_unresolved_supertype_names("child"),
            ["Alpha", "Zeta"]
        );
        assert_eq!(ctx.get_unresolved_supertype_names("base"), ["Other"]);
        assert!(ctx.get_unresolved_supertype_names("helper").is_empty());
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_a_second_call_is_a_memo_hit_and_reads_nothing", || {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        ask_everything(&ctx);
        let cold = ctx.profile();
        ask_everything(&ctx);
        let warm = ctx.profile();
        for (read, calls) in READS {
            let count = |p: &ContextProfile| p.reads.get(read).map_or(0, |c| c.calls);
            assert_eq!(count(&cold), calls, "{read} on the cold context");
            assert_eq!(count(&warm), calls, "{read} read again on a hit");
        }
        for (method, counts) in &warm.methods {
            assert_eq!(counts.calls, 2, "{method}");
            let hits = if *method == "is_indexed_file" { 2 } else { 1 };
            assert_eq!(
                counts.memo_hits, hits,
                "{method}: the file list was read by get_all_files"
            );
        }
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_with_the_memos_off_every_call_reads", || {
        let t = project();
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        ask_everything(&ctx);
        ask_everything(&ctx);
        let profile = ctx.profile();
        assert_eq!(profile.reads["nodes_by_name"].calls, 2);
        assert_eq!(
            profile.reads["file_by_path"].calls, 2,
            "no file list: one lookup per call"
        );
        assert_eq!(profile.reads["node_by_id"].calls, 6);
        assert!(profile.methods.values().all(|c| c.memo_hits == 0));
    }),
    ("rit_a_remembered_answer_is_the_stores_answer", || {
        let t = project();
        let warm = StoreContext::new(&t.store, t.root());
        let cold = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        for _ in 0..2 {
            assert_eq!(
                ids(warm.get_nodes_in_file("src/b.ts")),
                ids(cold.get_nodes_in_file("src/b.ts"))
            );
            assert_eq!(ids(warm.get_supertype_nodes("child")), ["base", "iface"]);
            assert_eq!(warm.get_all_files(), cold.get_all_files());
            assert_eq!(
                warm.is_indexed_file("tsconfig.json"),
                cold.is_indexed_file("tsconfig.json")
            );
            assert_eq!(warm.list_directories(""), cold.list_directories(""));
        }
    }),
];
