// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named,
};
use ::shared::EdgeKind;
#[test]
fn value_reads_are_deduplicated_with_metadata_and_forward_targets_are_available() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run() { use(TOKEN); use(TOKEN); } const TOKEN = 1;",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    let refs: Vec<_> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::References)
        .collect();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].source, named(&result, "run").id);
    assert_eq!(refs[0].target, named(&result, "TOKEN").id);
    assert_eq!(
        refs[0].metadata.as_ref().unwrap().get("valueRef"),
        Some(&serde_json::Value::Bool(true))
    );
    assert_eq!(
        (refs[0].line, refs[0].column, refs[0].provenance),
        (None, None, None)
    );
}

fn value_ref_edges(result: &::shared::ExtractionResult) -> Vec<&::shared::Edge> {
    result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::References)
        .collect()
}

// Pinned (tree-sitter.ts flushValueRefs declCounts gate, 1437): a name declared again in another scope
// (`const TOKEN` inside `other`) is counted against the file value, so the file value is no longer a target and
// no read of it links anywhere.
#[test]
fn recovery_u3_value_read_of_a_name_shadowed_elsewhere_links_nothing() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run() { use(TOKEN); } function other() { const TOKEN = 2; } const TOKEN = 1;",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    assert!(value_ref_edges(&result).is_empty());
}

// Pinned (tree-sitter.ts captureValueRefScope 1296-1314): only a value declared at file scope (parent `file:`,
// `class:`, `module:`, `struct:` or `enum:`) becomes a target; a constant inside a function is not one.
#[test]
fn recovery_u3_value_read_of_a_function_local_constant_links_nothing() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run() { const LOCAL_VALUE = 1; } function other() { use(LOCAL_VALUE); }",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    assert!(value_ref_edges(&result).is_empty());
}

// Pinned (tree-sitter.ts flushValueRefs scope loop 1441-1470): a file constant read by another file constant links that
// constant to the target, and a constant's read of its own name is excluded (`refName !== scope.name`).
#[test]
fn recovery_u3_file_constant_read_by_another_file_constant_links_once() {
    let result = extract_tree_sitter(
        "test.ts",
        "const LIMIT_A = 1;\nconst LIMIT_B = LIMIT_A + LIMIT_A;\nconst LIMIT_C = LIMIT_C;\n",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    let edges = value_ref_edges(&result);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, named(&result, "LIMIT_B").id);
    assert_eq!(edges[0].target, named(&result, "LIMIT_A").id);
}

// Pinned (tree-sitter.ts flushValueRefs scope loop 1441; value scopes from captureValueRefScope 1296-1314): a read at file level, outside any function or constant
// scope, has no source to attribute it to and links nothing.
#[test]
fn recovery_u3_value_read_at_file_level_links_nothing() {
    let result = extract_tree_sitter(
        "test.ts",
        "use(TOKEN);\nconst TOKEN = 1;\n",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    assert!(value_ref_edges(&result).is_empty());
}

// Fork 4fdda779 tree-sitter.ts:4412 passes identifier children to createNode;
// captureValueRefScope:1348-1349 and flushValueRefs:1464-1514 scan those exact reader nodes.
#[test]
fn rust_identifier_readers_do_not_scan_the_enclosing_initializer() {
    let result = extract_tree_sitter(
        "src/lib.rs",
        "const OTHER_LIMIT: u32 = 1;\nconst MAX_LIMIT: u32 = OTHER_LIMIT + 0;\nconst INIT_ALIAS: fn() = free_fn;\nfn reader() { consume(OTHER_LIMIT); }\n",
        &crate::rust::RustExtractor,
    );
    let edges = value_ref_edges(&result);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, named(&result, "reader").id);
    assert_eq!(edges[0].target, named(&result, "OTHER_LIMIT").id);
}
