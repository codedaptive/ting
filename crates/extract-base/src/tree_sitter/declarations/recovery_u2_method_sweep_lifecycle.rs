// codechi:test zit
//! Recovery U2, method sweep: the pinned extract() lifecycle (f2b04c92 tree-sitter.ts:962-1110) beyond what
//! core_state/recovery_u2_lifecycle.rs asserts: the file node's own fields, and the parse warning's error gate.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::Language;
use ::shared::NodeKind;

fn rust_functions() -> Native {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native
}

// Guard (tree-sitter.ts:1025-1038): the file node comes first, named by the path's base name, qualified and
// identified by the whole path, spanning line 1 to the source's line count at columns 0, and not exported.
#[test]
fn guard_recovery_u2_the_file_node_carries_the_pinned_identity_and_span() {
    let result = extract_checked("src/lib/sample.rs", "fn f() {}\n", &rust_functions());
    let file = &result.nodes[0];
    assert_eq!(
        (
            file.kind,
            file.id.as_str(),
            file.name.as_str(),
            file.qualified_name.as_str(),
            file.file_path.as_str(),
            file.language,
            (file.start_line, file.end_line, file.start_column, file.end_column),
            file.is_exported,
        ),
        (
            NodeKind::File,
            "file:src/lib/sample.rs",
            "sample.rs",
            "src/lib/sample.rs",
            "src/lib/sample.rs",
            Language::Rust,
            (1, 2, 0, 0),
            Some(false),
        )
    );
}

// Guard (tree-sitter.ts:1071-1079): the no-symbols warning needs a tree with errors, so a clean file with no
// symbols raises nothing.
#[test]
fn guard_recovery_u2_a_clean_file_without_symbols_raises_no_parse_warning() {
    let result = extract_checked("src/test.rs", "// only a comment\n", &rust_functions());
    assert_eq!(result.nodes.len(), 1);
    assert!(result.errors.is_empty(), "{:?}", result.errors);
}
