// codechi:test rit
//! Known-name lookups against a real store.

mod integration {
    use crate::context::ResolutionContext;
    use crate::test_support::{node, TempStore};
    use ::shared::{FileRecord, Language, NodeKind};

    use super::super::{MemoBounds, StoreContext};

    fn project() -> TempStore {
        let t = TempStore::new("known-names");
        let nodes = [
            node("a-late", NodeKind::Function, "Found", "a-late", "a.ts", Language::Typescript, 9),
            node("z-early", NodeKind::Function, "Found", "z-early", "a.ts", Language::Typescript, 1),
            node("other", NodeKind::Function, "Other", "other", "a.ts", Language::Typescript, 5),
        ];
        t.store
            .write_batch(&::store::StoreBatch {
                nodes: &nodes,
                edges: &[],
                references: &[],
                files: &[FileRecord {
                    path: "a.ts".into(),
                    content_hash: "h".into(),
                    language: Language::Typescript,
                    size: 1,
                    modified_at: 0,
                    indexed_at: 0,
                    node_count: 3,
                    errors: None,
                    test_level: None,
                    generated: None,
                    reads_env: None,
                }],
            })
            .expect("write fixture");
        t
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_absent_name_skips_the_store_read() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        let profile = ctx.profile();
        assert_eq!(profile.methods.get("get_nodes_by_name").map_or(0, |c| c.calls), 1);
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 0);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_present_name_returns_nodes_in_store_order() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let nodes = ctx.get_nodes_by_name("Found");
        assert_eq!(nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["z-early", "a-late"]);
        assert_eq!(ctx.profile().reads.get("nodes_by_name").map_or(0, |c| c.calls), 1);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_distinct_names_are_read_once_for_repeated_lookups() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        assert_eq!(ctx.shared_nodes_by_name("Found").len(), 2);
        assert!(ctx.shared_nodes_by_name("Missing").is_empty());
        assert_eq!(ctx.get_nodes_by_name("Other").len(), 1);
        assert_eq!(ctx.get_nodes_by_name("Found").len(), 2);
        assert_eq!(ctx.profile().reads.get("distinct_node_names").map_or(0, |c| c.calls), 1);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_no_memo_reads_every_absent_lookup_without_a_name_set() {
        let t = project();
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        assert!(ctx.shared_nodes_by_name("Missing").is_empty());
        let profile = ctx.profile();
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 2);
        assert_eq!(profile.reads.get("distinct_node_names").map_or(0, |c| c.calls), 0);
    }
}
