//! Known-name lookups through graph reads.

mod integration {
    use graph_memory::MemoryGraph;
    use resolve_test_project::TempProject;
    use graph_api::FileWrites;
    use resolve_base_model::context::ResolutionContext;
    use resolve_base_model::test_support::node;
    use ::shared_model::{FileRecord, Language, NodeKind};

    use resolve_base_store::{MemoBounds, StoreContext};

    fn project() -> TempProject<MemoryGraph> {
        let t = TempProject::new("known-names", |_| MemoryGraph::default());
        let nodes = [
            node("a-late", NodeKind::Function, "Found", "a-late", "src/a.ts", Language::Typescript, 9),
            node("z-early", NodeKind::Function, "Found", "z-early", "src/a.ts", Language::Typescript, 1),
            node("other", NodeKind::Function, "Other", "other", "src/a.ts", Language::Typescript, 5),
        ];
        t.store
            .write_batch(&graph_api::StoreBatch {
                nodes: &nodes,
                edges: &[],
                references: &[],
                files: &[FileRecord {
                    path: "src/a.ts".into(),
                    content_hash: "h".into(),
                    language: Language::Typescript,
                    size: 1,
                    modified_at: 0,
                    indexed_at: 0,
                    node_count: 3,
                    errors: None,
                    generated: None,
                }],
            })
            .expect("write fixture");
        t
    }

    #[test]
    fn zit_absent_name_skips_the_store_read() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        let profile = ctx.profile();
        assert_eq!(profile.methods.get("get_nodes_by_name").map_or(0, |c| c.calls), 1);
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 0);
    }

    #[test]
    fn zit_present_name_returns_nodes_in_store_order() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let nodes = ctx.get_nodes_by_name("Found");
        assert_eq!(nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["z-early", "a-late"]);
        assert_eq!(ctx.profile().reads.get("nodes_by_name").map_or(0, |c| c.calls), 1);
    }

    #[test]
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
    fn zit_no_memo_reads_every_absent_lookup_without_a_name_set() {
        let t = project();
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        assert!(ctx.get_nodes_by_name("Missing").is_empty());
        assert!(ctx.shared_nodes_by_name("Missing").is_empty());
        let profile = ctx.profile();
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 2);
        assert_eq!(profile.reads.get("distinct_node_names").map_or(0, |c| c.calls), 0);
    }

    #[test]
    fn an_indexed_path_with_either_separator_counts_even_when_absent_on_disk() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src/a.ts"));
        assert!(ctx.file_exists(r"src\a.ts"));
        assert!(!ctx.file_exists(r"src\absent.ts"));
        assert_eq!(ctx.profile().reads["all_files"].calls, 1);
        assert_eq!(ctx.profile().reads["disk:is_file"].calls, 1);
        let live = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        assert!(!live.file_exists("src/a.ts"));
    }
}
