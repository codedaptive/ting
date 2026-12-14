use project_fake::Observed as FakeReads;
use project_fake::{node};
use resolve_context_memory::MemoryContext;
use tool_suspects_rank::SuspectFacts;
use tool_suspects_store::StoreFacts;

#[test]
fn unit_a_std_names_are_language_scoped() {
    let reads = FakeReads::default();
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    assert!(facts.is_std_method("rust", "unwrap"));
    assert!(facts.is_std_method("swift", "append"));
    assert!(facts.is_std_method("vbnet", "ToString"));
    assert!(!facts.is_std_method("vbnet", "ShowInfo"));
    assert!(!facts.is_std_method("rust", "not_a_standard_method"));
    assert!(!facts.is_std_method("python", "unwrap"));
    assert!(!facts.is_std_method("not-a-language", "unwrap"));
}

#[test]
fn unit_a_workspace_map_expands_members() {
    let reads = FakeReads::default();
    let mut context = MemoryContext::default();
    context.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    context.add_disk_file("crates/a-b/Cargo.toml", "[package]\nname = \"a-b\"\n");
    let map = StoreFacts::new(&reads, &context).cargo_crate_map();
    assert!(map.contains(&("a_b".into(), "crates/a-b".into())), "{map:?}");
}

#[test]
fn unit_a_workspace_map_without_root_is_empty() {
    let reads = FakeReads::default();
    let mut context = MemoryContext::default();
    context.add_disk_file("crates/a-b/Cargo.toml", "[package]\nname = \"a-b\"\n");
    assert!(StoreFacts::new(&reads, &context).cargo_crate_map().is_empty());
}

#[test]
fn unit_a_definitions_filter_name_language_and_kind() {
    let reads = FakeReads {
        nodes: vec![
            node("1", "f", "function", "rust", "a.rs", 1),
            node("2", "f", "method", "rust", "b.rs", 2),
            node("3", "f", "struct", "rust", "c.rs", 3),
            node("4", "f", "method", "swift", "d.swift", 4),
            node("5", "g", "function", "rust", "e.rs", 5),
        ],
        ..Default::default()
    };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    assert_eq!(facts.definitions("f", "rust"), 2);
    assert_eq!(facts.definitions("f", "swift"), 1);
    assert_eq!(facts.definitions("f", "go"), 0);
}

#[test]
fn unit_a_imports_keep_only_import_nodes_in_read_order() {
    let reads = FakeReads {
        nodes: vec![
            node("1", "Z", "import", "swift", "a.swift", 1),
            node("2", "not_import", "function", "swift", "a.swift", 2),
            node("3", "A", "import", "swift", "a.swift", 3),
            node("4", "other_file", "import", "swift", "b.swift", 4),
        ],
        ..Default::default()
    };
    let context = MemoryContext::default();
    assert_eq!(StoreFacts::new(&reads, &context).imports("a.swift"), vec!["Z", "A"]);
}

#[test]
fn unit_a_failures_return_neutral() {
    let reads = FakeReads {
        fail_name: true,
        fail_file: true,
        ..Default::default()
    };
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    assert_eq!(facts.definitions("f", "rust"), 0);
    assert!(facts.imports("a.rs").is_empty());
}
