// codechi:test zit
//! `swift_property_info`: a Swift property's bound name, whether it is a `let`, and whether it is computed
//! (f2b04c92 tree-sitter.ts:295-325), read on the Swift grammar's own parse.

use super::swift_property_info;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

fn info(kind: &str, source: &str) -> (Option<String>, bool, bool) {
    let mut info = None;
    with_syntax("swift", source, |root| {
        let node = find(root, kind).expect("property node");
        let (name, is_let, is_computed) = swift_property_info(node, &WalkSource::utf8(source));
        info = Some((name.map(|n| source[n.byte_range()].to_string()), is_let, is_computed));
    });
    info.expect("info")
}

// tree-sitter.ts:315-324: a stored `let` is named by its bound identifier and is a let, not computed.
#[test]
fn a_stored_let_is_a_named_let() {
    assert_eq!(info("property_declaration", "let answer = 42"), (Some("answer".into()), true, false));
}

// tree-sitter.ts:320: a `var` binding is not a let.
#[test]
fn a_stored_var_is_not_a_let() {
    assert_eq!(info("property_declaration", "var count = 1"), (Some("count".into()), false, false));
}

// tree-sitter.ts:321-323: a getter block makes the property computed.
#[test]
fn a_getter_block_makes_the_property_computed() {
    assert_eq!(
        info("property_declaration", "var total: Int { return 1 }"),
        (Some("total".into()), false, true)
    );
}

// tree-sitter.ts:291-294, 324: a tuple pattern gives its first bound name.
#[test]
fn a_tuple_pattern_gives_its_first_name() {
    assert_eq!(info("property_declaration", "let (a, b) = (1, 2)").0, Some("a".into()));
}

// tree-sitter.ts:321-323: a protocol requirement's accessor block makes it computed.
#[test]
fn a_protocol_property_requirement_is_computed() {
    let (name, _, is_computed) = info("protocol_property_declaration", "protocol P { var q: Int { get } }");
    assert_eq!((name, is_computed), (Some("q".into()), true));
}
