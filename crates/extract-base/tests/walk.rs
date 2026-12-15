use extract_base_context::ExtractCancel;
use extract_base::rust::RustExtractor;
use extract_base::tree_sitter::{extract_tree_sitter_with, read_a_tree};
use shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind, Severity};

const STAMP: i64 = 1_700_000_000_123;
fn walk(source: &str, values: bool) -> ExtractionResult {
    extract_tree_sitter_with(
        "src/test.rs",
        source,
        &RustExtractor,
        &ExtractCancel::new(),
        STAMP,
        values,
        None,
    )
    .unwrap()
}

#[test]
fn untimed_walk_stamps_the_file_and_children_and_reports_utf16_columns() {
    let prefix = "/*🍀*/ ";
    let result = walk(&format!("{prefix}fn run() {{}}\n"), true);
    assert_eq!(result.duration_ms, 0.0);
    assert!(result.nodes.iter().all(|n| n.updated_at == STAMP));
    let [file, run] = result.nodes.as_slice() else {
        panic!("{:?}", result.nodes)
    };
    assert_eq!((file.kind, file.name.as_str(), file.end_line), (NodeKind::File, "test.rs", 2));
    assert_eq!((run.start_line, run.start_column), (1, prefix.encode_utf16().count() as u32));
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == file.id && e.target == run.id));
}

#[test]
fn whole_file_reads_deduplicate_callbacks_and_ignore_shadowed_values() {
    for (enabled, local, expected) in [(true, "", true), (false, "", false), (true, "let OTHER_LIMIT = 2;", false)] {
        let source = format!("const OTHER_LIMIT: u32 = 1;\nfn reader() {{ {local} consume(OTHER_LIMIT, OTHER_LIMIT); }}");
        let result = walk(&source, enabled);
        let values: Vec<_> = result.edges.iter().filter(|e| e.kind == EdgeKind::References).collect();
        assert_eq!(values.len(), usize::from(expected), "{source}");
        if let Some(edge) = values.first() {
            assert_eq!(edge.metadata.as_ref().unwrap()["valueRef"], true);
            assert!(result.nodes.iter().any(|n| n.name == "reader" && n.id == edge.source));
            assert!(result.nodes.iter().any(|n| n.name == "OTHER_LIMIT" && n.id == edge.target));
        }
    }

    let result = walk(
        "fn a() {\n use_it(cb, unknown);\n use_it(cb); }\nfn b() { use_it(cb); } fn cb() {}",
        false,
    );
    let callbacks: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| (r.reference_name.as_str(), r.line))
        .collect();
    assert_eq!(callbacks, [("cb", 2), ("cb", 4)]);
}

#[test]
fn malformed_files_keep_the_file_node_and_warn_only_if_no_symbols_survive() {
    for (source, warning) in [("let = ;", true), ("fn kept() {} let = ;", false)] {
        let result = walk(source, true);
        assert!(read_a_tree(&result));
        assert_eq!(result.nodes.len(), if warning { 1 } else { 2 });
        assert_eq!(result.errors.len(), usize::from(warning));
        if let Some(error) = result.errors.first() {
            assert_eq!(error.severity, Severity::Warning);
            assert_eq!(error.code.as_deref(), Some("parse_error"));
            assert!(error.message.contains("src/test.rs: parse produced no symbols"));
        }
    }
}

#[test]
fn command_attributes_stop_at_the_next_declaration() {
    let source = "#[tauri :: command]\n// note\n#[allow(dead_code)]\nfn greet() {}\n#[tauri::command]\nstruct S;\nfn after() {}";
    let result = walk(source, true);
    let decorators = |name: &str| result.nodes.iter().find(|n| n.name == name).unwrap().decorators.as_deref();
    assert_eq!(decorators("greet").unwrap(), ["tauri::command"]);
    assert_eq!(decorators("after"), None);
}

#[test]
fn route_macros_reference_top_level_handler_paths_at_their_first_token() {
    let source = "fn mount() { routes![api::show, [nested], index]; catchers![lost]; other![skip]; }";
    let result = walk(source, true);
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.column))
        .collect();
    assert_eq!(
        refs,
        ["api::show", "index", "lost"].map(|name| (name, source.find(name).unwrap() as u32))
    );
}
