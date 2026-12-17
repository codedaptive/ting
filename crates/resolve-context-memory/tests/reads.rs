#[test]
fn memory_context_reads() {
    use resolve_context_memory::MemoryContext;
    use shared_model::fixtures::node;
    use shared_model::{Language, NodeKind};
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("m", NodeKind::Module, "Main", "app.Main", "src/main.cbl", Language::Cobol, 1));
    ctx.add_file("src/main.cbl", "module\r\n");
    ctx.add_disk_file("config", "x");
    resolve_base_model::contract::resolution_context(&ctx);
}

#[test]
fn builders_preserve_order_and_last_disk_text() {
    use resolve_base_model::context::ResolutionContext;
    use shared_model::fixtures::node;
    use resolve_context_memory::{context_of, disk_context};
    use shared_model::{Language, NodeKind};
    let make = |file| node(file, NodeKind::Function, "run", "run", file, Language::Rust, 1);
    let ctx = context_of(vec![make("a.rs"), make("b.rs")]);
    assert_eq!(ctx.get_nodes_by_name("run"), [make("a.rs"), make("b.rs")]);
    let disk = disk_context(&[("a.rs", "old".into()), ("a.rs", "new".into())]);
    assert_eq!(disk.read_file("a.rs").as_deref(), Some("new"));
    assert!(disk.get_all_files().is_empty());
}

#[test]
fn indexed_graph_connects_supplied_declarations() {
    use resolve_base_model::context::ResolutionContext;
    use shared_model::fixtures::node;
    use resolve_context_memory::graph;
    use shared_model::{Language, NodeKind};
    assert!(graph(vec![], &[], &[]).get_all_files().is_empty());
    let class = |id| node(id, NodeKind::Class, id, id, "file", Language::Ruby, 1);
    let ctx = graph(vec![class("Base"), class("Child")], &[("file", "class Child < Base")], &[("Child", "Base"), ("Child", "Missing")]);
    assert_eq!(ctx.get_unresolved_supertype_names("Child"), ["Missing"]);
    assert_eq!(ctx.get_supertype_nodes("Child"), [class("Base")]);
    assert!(ctx.is_indexed_file("file"));
    assert_eq!(ctx.read_file("file").unwrap(), "class Child < Base");
}

#[test]
fn namespace_imports_select_indexed_exports() {
    use resolve_context_memory::{BoundImport, graph};
    let binding = BoundImport { file: "use.ts", local: "tool.run", target: "export", confidence: 0.9, admit: true };
    resolve_base_model::contract::import_strategy(&binding, graph);
}

#[test]
fn named_imports_require_a_target_and_can_skip_admission() {
    use resolve_base_model::{driver::ImportStrategy, test_support::uref};
    use shared_model::fixtures::node;
    use resolve_context_memory::{BoundImport, context_of};
    use shared_model::{EdgeKind, Language::Typescript, NodeKind::Function};
    let binding = BoundImport { file: "a", local: "alias", target: "export", confidence: 0.5, admit: false };
    let r = uref("caller", "alias", EdgeKind::Calls.into(), "a", Typescript, 1);
    assert!(binding.resolve_via_import(&r, &context_of(vec![])).is_none());
    let ctx = context_of(vec![node("export", Function, "run", "run", "lib", Typescript, 1)]);
    assert!(!binding.admits(&r, &ctx));
    assert!(!binding.binds_namespace(&r, "alias", &ctx));
    assert_eq!(binding.resolve_via_import(&r, &ctx).unwrap().confidence, 0.5);
}
