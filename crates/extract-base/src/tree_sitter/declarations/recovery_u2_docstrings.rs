// codechi:test zit
//! Recovery U2, docstrings: the pinned `docstringFor` returns the body docstring when there is no preceding comment,
//! keeps the preceding comment when the body is empty, and documents nothing when neither source exists. These are
//! guards on covered combinations, not RED cases.

use crate::tree_sitter::test_support::named;
use crate::tree_sitter::test_support::run;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::LanguageHooks;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct BodyDoc(&'static str);
impl LanguageHooks for BodyDoc {
    fn body_docstring(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "function_item").then(|| self.0.to_string())
    }
}

fn docstring_with_body(source: &str, body: &'static str) -> Option<String> {
    let result = run(
        source,
        &Config {
            hooks: Box::new(BodyDoc(body)),
            ..Default::default()
        },
    );
    named(&result, "f").docstring.clone()
}

#[test]
fn recovery_u2_a_body_docstring_without_a_preceding_comment_is_the_whole_docstring() {
    assert_eq!(
        docstring_with_body("fn f() {}", "Body prose").as_deref(),
        Some("Body prose")
    );
}

#[test]
fn recovery_u2_an_empty_body_docstring_leaves_the_preceding_comment_as_the_docstring() {
    assert_eq!(
        docstring_with_body("/// Before prose\nfn f() {}", "").as_deref(),
        Some("Before prose")
    );
}

#[test]
fn recovery_u2_no_preceding_comment_and_an_empty_body_docstring_documents_nothing() {
    assert_eq!(docstring_with_body("fn f() {}", ""), None);
}
