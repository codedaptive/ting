//! `StoreContext::profile` over a real store: each trait call and the store read behind it counted, a nested call
//! without time.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_each_call_counts_the_method_and_its_reads", || {
        let t = TempStore::new("profile-calls");
        let ctx = StoreContext::new(&t.store, t.root());
        ctx.get_nodes_by_name("a");
        ctx.get_nodes_by_name("b");
        ctx.read_file("missing.ts");
        ctx.get_supertype_nodes("nobody");
        let profile = ctx.profile();
        assert_eq!(profile.methods["get_nodes_by_name"].calls, 2);
        assert_eq!(
            profile.reads.get("nodes_by_name").map_or(0, |c| c.calls),
            0,
            "no node has either name, so the known-names set answers both"
        );
        assert_eq!(profile.reads["distinct_node_names"].calls, 1);
        assert_eq!(profile.methods["read_file"].calls, 1);
        assert_eq!(profile.reads["disk:read_file"].calls, 1);
        assert_eq!(profile.reads["edges_out"].calls, 1);
        assert!(
            !profile.reads.contains_key("node_by_id"),
            "no edge, no target read"
        );
    }),
    ("zit_a_nested_method_call_adds_no_time", || {
        let t = TempStore::new("profile-nested");
        t.write("src/a.ts", "a\nb\n");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.read_lines("src/a.ts").is_some());
        let profile = ctx.profile();
        assert_eq!(profile.methods["read_lines"].calls, 1);
        assert_eq!(profile.methods["read_file"].calls, 1);
        assert_eq!(profile.reads["disk:read_file"].calls, 1);
        assert_eq!(profile.methods["read_file"].nanos, 0);
        assert!(profile.methods["read_lines"].nanos > 0);
    }),
];
