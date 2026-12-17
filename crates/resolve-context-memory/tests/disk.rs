#[test]
fn disk_paths_distinguish_existence_from_readability() {
    use resolve_base_model::context::ResolutionContext;
    let disk = resolve_context_memory::MemoryContext::rooted_disk("/project", &[("../config".into(), "x".into())], &["empty"]);
    assert!(disk.is_directory("empty") && disk.file_exists("empty"));
    assert!(!disk.file_exists("../config"));
    assert_eq!(disk.read_file("../config").as_deref(), Some("x"));
    assert_eq!(disk.project_root().unwrap(), std::path::Path::new("/project"));
}

#[test]
fn disk_fixture_reads_the_index_and_loose_files() {
    use resolve_base_model::context::ResolutionContext;
    use shared_model::fixtures::node;
    use shared_model::{Language, NodeKind};
    let mut ctx = resolve_context_memory::MemoryContext::rooted_disk("/project", &[("config", "x".into())], &[]);
    ctx.add_file("src/main.cbl", "module\r\n");
    ctx.add_node(node("m", NodeKind::Module, "Main", "app.Main", "src/main.cbl", Language::Cobol, 1));
    resolve_base_model::contract::resolution_context(&ctx);
    ctx.record_unresolved_supertype("m", "Other");
    assert_eq!(ctx.supertype_generation(), 1);
    assert_eq!(ctx.get_unresolved_supertype_names("m"), ["Other"]);
}

#[test]
fn root_and_read_counts_are_independent_of_existence_checks() {
    use resolve_base_model::context::ResolutionContext;
    use resolve_context_memory::MemoryContext;
    let mut ctx = MemoryContext::default();
    assert_eq!(ctx.project_root(), None);
    ctx.add_file("../shared", "content");
    let ctx = ctx.with_root("/project");
    assert_eq!(ctx.project_root().unwrap(), std::path::Path::new("/project"));
    assert!(ctx.file_exists("../shared"));
    assert_eq!(ctx.reads("../shared"), 0);
    assert_eq!(ctx.read_file("../shared").as_deref(), Some("content"));
    assert_eq!(ctx.read_file("missing"), None);
    assert_eq!(ctx.reads("../shared"), 1);
    assert_eq!(ctx.reads("missing"), 1);
}
