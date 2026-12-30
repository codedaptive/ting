// codechi:test rit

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
    fn zit_absent_name_reads_once_below_the_threshold() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        let profile = ctx.profile();
        assert_eq!(profile.methods.get("get_nodes_by_name").map_or(0, |c| c.calls), 1);
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 1);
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
    fn zit_distinct_names_are_not_read_below_the_threshold() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        assert_eq!(ctx.shared_nodes_by_name("Found").len(), 2);
        assert!(ctx.shared_nodes_by_name("Missing").is_empty());
        assert_eq!(ctx.get_nodes_by_name("Other").len(), 1);
        assert_eq!(ctx.get_nodes_by_name("Found").len(), 2);
        assert_eq!(ctx.profile().reads.get("distinct_node_names").map_or(0, |c| c.calls), 0);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_distinct_names_are_read_once_after_2048_misses() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        for _ in 0..2047 {
            ctx.note_name_miss();
        }
        assert_eq!(ctx.known_name("Missing"), None);
        assert_eq!(ctx.profile().reads.get("distinct_node_names").map_or(0, |c| c.calls), 0);

        ctx.note_name_miss();
        assert_eq!(ctx.known_name("Missing"), Some(false));
        assert_eq!(ctx.known_name("Found"), Some(true));
        assert_eq!(ctx.profile().reads.get("distinct_node_names").map_or(0, |c| c.calls), 1);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_absent_lookups_load_the_names_after_the_2048th_miss() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        for i in 0..2048 {
            assert!(ctx.get_nodes_by_name(&format!("Missing{i}")).is_empty());
        }
        assert!(ctx.get_nodes_by_name("Absent").is_empty());
        assert_eq!(ctx.get_nodes_by_name("Found").len(), 2);
        let profile = ctx.profile();
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 2049);
        assert_eq!(profile.reads.get("distinct_node_names").map_or(0, |c| c.calls), 1);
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
