// codechi:test zit
//! Sibling tests for `quoted_identifier`: the pinned `/^(['"])([A-Za-z_$][\w$]*)\1$/` (f2b04c92 tree-sitter.ts:707-716,
//! quotedIdentifier 713) on native TypeScript strings.

use super::quoted_identifier;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "'svc'; \"getItems\"; '$x_1'; 'a.b'; 'a b'; 'a\\nb'; ''; `tpl`; ident;";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn quoted(kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the literal");
        answer = Some(quoted_identifier(Some(node), &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:715: a single- or double-quoted identifier gives the text between the quotes.
#[test]
fn a_quoted_identifier_gives_its_name() {
    assert_eq!(quoted("string", "'svc'").as_deref(), Some("svc"));
    assert_eq!(quoted("string", "\"getItems\"").as_deref(), Some("getItems"));
}

// tree-sitter.ts:715 (`[A-Za-z_$][\w$]*`): `$` and `_` are identifier characters.
#[test]
fn dollar_and_underscore_are_identifier_characters() {
    assert_eq!(quoted("string", "'$x_1'").as_deref(), Some("$x_1"));
}

// tree-sitter.ts:715: a dot, a space or an escape is no identifier character.
#[test]
fn a_string_that_is_no_identifier_gives_none() {
    assert_eq!(quoted("string", "'a.b'"), None);
    assert_eq!(quoted("string", "'a b'"), None);
    assert_eq!(quoted("string", "'a\\nb'"), None);
}

// tree-sitter.ts:715: an empty string names nothing.
#[test]
fn an_empty_string_gives_none() {
    assert_eq!(quoted("string", "''"), None);
}

// tree-sitter.ts:714: only a `string` node is read; a template literal or an identifier is not one.
#[test]
fn a_node_that_is_no_string_gives_none() {
    assert_eq!(quoted("template_string", "`tpl`"), None);
    assert_eq!(quoted("identifier", "ident"), None);
}

// tree-sitter.ts:714: no node gives none.
#[test]
fn no_node_gives_none() {
    assert_eq!(quoted_identifier(None, &WalkSource::utf8(SOURCE)), None);
}
