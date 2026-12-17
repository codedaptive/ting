// codechi:test zit
//! Recovery U2, shared helpers: the pinned node identity (generateNodeId and the per-extraction allocator's same-line
//! rule), comment-marker cleaning, the directive test that docstring skipping reads, and the trailing-comment rule
//! (followsCodeOnItsLine) that keeps a comment after code out of the next declaration's docstring.

use super::native_fixture::Native;
use super::observe::{extract_checked, node_named};
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::Node;

fn typescript_functions() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    native
}

// Expected: a node id is the kind, a colon, then a 32-character hash, as the pinned generateNodeId forms it.
#[test]
fn recovery_u2_a_node_id_is_its_kind_and_a_32_character_hash() {
    let result = extract_checked("src/test.rs", "fn f() {}", &{
        let mut native = Native::new("rust", Language::Rust);
        native.functions = &["function_item"];
        native
    });
    let id = node_named(&result, "f").map(|n| n.id.clone()).expect("f");
    assert_eq!(id.strip_prefix("function:").map(str::len), Some(32));
}

// Guard, covered (tree-sitter-helpers.ts:36-46): a second declaration with the same name, kind and line but a later
// column takes the first identity with its zero-based column (10) appended, so the two identities stay distinct.
#[test]
fn recovery_u2_a_same_line_redeclaration_takes_its_column_into_its_identity() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    let result = extract_checked("src/test.rs", "fn f() {} fn f() {}", &native);
    let fs: Vec<&Node> = result.nodes.iter().filter(|n| n.name == "f").collect();
    assert_eq!(fs.len(), 2);
    assert_eq!(fs[1].id, format!("{}:10", fs[0].id));
}

// Expected: a block comment's delimiters are removed and its text trimmed when it becomes a docstring.
#[test]
fn recovery_u2_a_block_comment_docstring_has_its_markers_removed() {
    let result = extract_checked("src/test.ts", "/** Doc */\nfunction f() {}", &typescript_functions());
    assert_eq!(node_named(&result, "f").and_then(|n| n.docstring.clone()).as_deref(), Some("Doc"));
}

// Expected: a line comment's leading slashes and space are removed when it becomes a docstring.
#[test]
fn recovery_u2_a_line_comment_docstring_has_its_marker_removed() {
    let result = extract_checked("src/test.ts", "// Line one\nfunction g() {}", &typescript_functions());
    assert_eq!(node_named(&result, "g").and_then(|n| n.docstring.clone()).as_deref(), Some("Line one"));
}

// Expected: with docstring skipping of directives on, a `//nolint` directive is passed over and the comment above it
// is the docstring.
#[test]
fn recovery_u2_a_directive_is_skipped_for_the_docstring_when_the_option_is_on() {
    let mut native = typescript_functions();
    native.walker_options = || WalkerOptions {
        docstring_skips_directives: true,
        ..Default::default()
    };
    let result = extract_checked("src/test.ts", "// Real doc\n//nolint:errcheck\nfunction f() {}", &native);
    let doc = node_named(&result, "f").and_then(|n| n.docstring.clone()).expect("docstring");
    assert!(doc.contains("Real doc"));
    assert!(!doc.contains("nolint"));
}

// Guard, covered (tree-sitter-helpers.ts:211-221, 257-261): with trailing-comment skipping on, a comment that follows
// code on its line (a program-level sibling after `const n = 4;`) is not the next declaration's docstring, while a
// comment on its own line is. The rule applies only under the option: by default the same comment is the docstring.
#[test]
fn recovery_u2_a_comment_after_code_on_its_line_is_not_the_next_docstring() {
    let mut skipping = typescript_functions();
    skipping.walker_options = || WalkerOptions {
        docstring_skips_trailing_comments: true,
        ..Default::default()
    };
    let doc = |source: &str, native: &Native| {
        node_named(&extract_checked("src/test.ts", source, native), "b").and_then(|n| n.docstring.clone())
    };
    let trailing = "const n = 4; // four\nfunction b() {}";
    assert_eq!(doc(trailing, &skipping), None);
    assert_eq!(doc("const n = 4;\n// before\nfunction b() {}", &skipping).as_deref(), Some("before"));
    assert_eq!(doc(trailing, &typescript_functions()).as_deref(), Some("four"));
}
