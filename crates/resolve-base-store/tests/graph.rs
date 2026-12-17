use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use resolve_base_model::context::ResolutionContext;
use shared_model::fixtures::node;
use resolve_base_store::{MemoBounds, StoreContext};
use resolve_test_project::TempProject;
use shared_model::{FileRecord, Language, NodeKind};

#[test]
fn graph_context_reads() {
    let t = TempProject::new("graph-context", |_| MemoryGraph::default());
    let path = "src/main.cbl";
    t.write(path, "module\r\n");
    t.write("config", "x");
    assert!(!StoreContext::new(&t.store, t.root()).has_cobol_module());
    t.store.write_batch(&StoreBatch {
        nodes: &[node("m", NodeKind::Module, "Main", "app.Main", path, Language::Cobol, 1)],
        files: &[FileRecord {
            path: path.into(), language: Language::Cobol, content_hash: "h".into(),
            size: 8, node_count: 1, modified_at: 0, indexed_at: 0, errors: None, generated: None,
        }],
        ..Default::default()
    }).unwrap();
    for bounds in [MemoBounds::default(), MemoBounds::none()] {
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), bounds);
        assert_eq!(ctx.project_root(), Some(t.root()));
        resolve_base_model::contract::resolution_context(&ctx);
        assert!(ctx.errors.take().is_none());
        let before = ctx.profile();
        ctx.get_nodes_in_file(path);
        assert_eq!(ctx.profile().reads["nodes_by_file"].calls - before.reads["nodes_by_file"].calls,
                   u64::from(bounds.nodes_in_file == 0));
    }
}

#[test]
fn module_sources() {
    let graph = MemoryGraph::default();
    let mut tree = source_memory::MemorySource::default();
    tree.insert("/repo/src/lib.rs", "pub mod a;", 1);
    tree.insert("/repo/bad", [0xff], 2);
    tree.insert("/outside", "elsewhere", 3);
    let ctx = StoreContext::with_sources(&graph, "/repo", &tree);
    assert_eq!(ctx.read_file("src/lib.rs").as_deref(), Some("pub mod a;"));
    assert!(ctx.file_exists("src/lib.rs") && ctx.file_exists("src"));
    assert!(!ctx.file_exists("../outside") && !ctx.file_exists("missing"));
    assert_eq!(ctx.read_file("bad"), None);
    assert_eq!(ctx.read_file("missing"), None);
}
