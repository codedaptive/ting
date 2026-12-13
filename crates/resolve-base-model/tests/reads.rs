use graph_data::GraphError;
use resolve_base_model::{ReadErrors, types::ResolvedBy::*};
use resolve_base_model::context::file_lines::{split_lines, stem_index};

#[test]
fn reads_keep_the_first_failure_until_taken() {
    let errors = ReadErrors::default();
    assert_eq!(errors.keep(Ok(7)), 7);
    assert_eq!(errors.take(), None);
    assert_eq!(errors.keep::<Option<String>>(Err(GraphError::ReadOnly)), None);
    assert!(errors.keep::<Vec<u8>>(Err(GraphError::ReservedPin)).is_empty());
    assert_eq!(errors.keep(Ok(8)), 8);
    assert_eq!(errors.take(), Some(GraphError::ReadOnly));
    assert_eq!(errors.take(), None);
    errors.keep::<()>(Err(GraphError::ReservedPin));
    assert_eq!(errors.take(), Some(GraphError::ReservedPin));
}

#[test]
fn names_keep_their_metadata_spelling() {
    for (value, expected) in [
        (ExactMatch, "exact-match"), (Import, "import"), (QualifiedName, "qualified-name"),
        (Framework, "framework"), (Fuzzy, "fuzzy"), (InstanceMethod, "instance-method"),
        (FilePath, "file-path"), (FunctionRef, "function-ref"),
    ] {
        assert_eq!(value.as_str(), expected);
    }
}

#[test]
fn lines_and_stems_preserve_empty_and_non_ascii_parts() {
    assert_eq!(&*split_lines(""), [""]);
    assert_eq!(&*split_lines("one\r\n\ntwo\r\r\n"), ["one", "", "two\r", ""]);
    let files = ["a/Ä.cpy", "b\\ä", ".cpy", "a.b.c"].map(String::from);
    let index = stem_index(&files);
    assert_eq!(index["ä"], files[..2]);
    assert_eq!(index[".cpy"], [".cpy"]);
    assert_eq!(index["a.b"], ["a.b.c"]);
    assert!(stem_index(&[]).is_empty());
}

#[test]
fn memory_context_reads() {
    use resolve_base_model::{context::MemoryContext, test_support::node};
    use shared_model::{Language, NodeKind};
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("m", NodeKind::Module, "Main", "app.Main", "src/main.cbl", Language::Cobol, 1));
    ctx.add_file("src/main.cbl", "module\r\n");
    ctx.add_disk_file("config", "x");
    resolve_base_model::contract::resolution_context(&ctx);
}

#[test]
fn new_resolution_preserves_inputs_and_starts_without_overrides() {
    use resolve_base_model::{test_support::uref, types::ResolvedRef};
    use shared_model::{EdgeKind, Language};
    let mut r = uref("a", "b", EdgeKind::Calls.into(), "lib.rs", Language::Rust, 1);
    assert_eq!((r.line, r.column, r.row_id), (1, 10, None));
    assert!(r.candidates.is_none() && r.name_tail.is_none());
    r.row_id = Some(9);
    for confidence in [0.0, 0.5, 1.0] {
        let result = ResolvedRef::new(&r, "target", confidence, Import);
        assert_eq!(result.original, r);
        assert_eq!(result.target_node_id, "target");
        assert_eq!((result.confidence, result.resolved_by), (confidence, Import));
        assert!(result.edge_kind.is_none() && result.metadata.is_none());
        assert!(!result.by_name && result.also_targets.is_empty());
    }
}

#[test]
fn fixture_source_positions_and_declarations_are_file_specific() {
    use resolve_base_model::{context::ResolutionContext, test_support::*};
    use shared_model::{EdgeKind, Language, NodeKind};
    let make = |file| node(file, NodeKind::Function, "run", "run", file, Language::Rust, 1);
    let ctx = context_of(vec![make("a.rs"), make("b.rs")]);
    assert_eq!(declared(&ctx, "b.rs", "run"), make("b.rs"));
    assert_eq!(ctx.get_nodes_by_name("run"), [make("a.rs"), make("b.rs")]);
    assert_eq!(make("a.rs").end_line, 11);
    assert!(make("a.rs").signature.is_none());
    let disk = disk_context(&[("a.rs", "old".into()), ("a.rs", "new".into())]);
    assert_eq!(disk.read_file("a.rs").as_deref(), Some("new"));
    assert!(disk.get_all_files().is_empty());
    for (source, line, column) in [("run", 1, 0), ("\nα run run", 2, 3)] {
        let r = source_ref(source, "run", "run", "a", "a.rs", EdgeKind::Calls.into());
        assert_eq!((r.line, r.column, r.language), (line, column, Language::Rust));
    }
}

#[test]
fn absent_fixture_declaration() {
    use resolve_base_model::test_support::{context_of, declared};
    let error = std::panic::catch_unwind(|| declared(&context_of(vec![]), "a.rs", "missing")).unwrap_err();
    assert_eq!(error.downcast_ref::<String>().unwrap(), "a.rs: no missing");
}

#[test]
fn absent_fixture_text() {
    use resolve_base_model::test_support::source_ref;
    let error = std::panic::catch_unwind(|| {
        source_ref("", "run", "run", "a", "a.rs", shared_model::EdgeKind::Calls.into())
    }).unwrap_err();
    assert_eq!(error.downcast_ref::<String>().unwrap(), "`run` is written in the fixture");
}
