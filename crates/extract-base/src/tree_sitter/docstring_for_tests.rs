// codechi:test zit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, LanguageHooks,
    WalkerOptions,
};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct BodyDoc;
impl LanguageHooks for BodyDoc {
    fn body_docstring(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "function_item").then(|| "Body prose".into())
    }
}
#[test]
fn preceding_and_body_docstrings_join_with_one_blank_line() {
    let result = run(
        "/// Before prose\nfn f() {}",
        &Config {
            hooks: Box::new(BodyDoc),
            ..Default::default()
        },
    );
    assert_eq!(
        named(&result, "f").docstring.as_deref(),
        Some("Before prose\n\nBody prose")
    );
}

fn go_doc_options() -> WalkerOptions {
    WalkerOptions {
        docstring_skips_trailing_comments: true,
        docstring_skips_detached_comments: true,
        docstring_skips_directives: true,
        ..Default::default()
    }
}

fn docstring_of(source: &str, name: &str, options: fn() -> WalkerOptions) -> Option<String> {
    let result = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            options,
            ..Default::default()
        },
    );
    named(&result, name).docstring.clone()
}

#[test]
fn a_comment_after_code_on_its_line_documents_nothing_when_trailing_comments_are_skipped() {
    let source = "const x = 1; // the one.\n// Doc prose.\nfunction f() {}";
    assert!(docstring_of(source, "f", WalkerOptions::default)
        .is_some_and(|doc| doc.contains("the one.")));
    assert_eq!(
        docstring_of(source, "f", go_doc_options),
        Some("Doc prose.".to_string())
    );
}

#[test]
fn a_comment_a_blank_line_separates_from_its_declaration_documents_nothing_when_detached_are_skipped(
) {
    let source = "// Banner\n\n// Doc prose.\nfunction f() {}";
    assert!(
        docstring_of(source, "f", WalkerOptions::default).is_some_and(|doc| doc.contains("Banner"))
    );
    assert_eq!(
        docstring_of(source, "f", go_doc_options),
        Some("Doc prose.".to_string())
    );
}

#[test]
fn comment_directives_leave_the_docstring_text_and_a_directive_only_comment_documents_nothing() {
    let source =
        "// Doc prose.\n//go:embed static\nfunction f() {}\n//nolint:errcheck\nfunction g() {}";
    assert_eq!(
        docstring_of(source, "f", go_doc_options),
        Some("Doc prose.".to_string())
    );
    assert!(docstring_of(source, "f", WalkerOptions::default)
        .is_some_and(|doc| doc.contains("go:embed static")));
    assert_eq!(docstring_of(source, "g", go_doc_options), None);
    assert!(docstring_of(source, "g", WalkerOptions::default)
        .is_some_and(|doc| doc.contains("nolint:errcheck")));
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "declarations/recovery_u2_docstrings.rs"]
mod recovery_u2_docstrings;
#[path = "declarations/recovery_u2_helpers.rs"]
mod recovery_u2_helpers;
