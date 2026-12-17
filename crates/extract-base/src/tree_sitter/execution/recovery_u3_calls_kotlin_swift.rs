// codechi:test zit
//! Test-only Kotlin and Swift callee and receiver controls for the generic call port (recovery U3). Each expectation
//! is the pinned name from f2b04c92 src/extraction/tree-sitter.ts: the callee fallback (5998-6012), the receiver
//! branches (6072-6130), the call-result chains (6171-6238) and extractKotlinInfixCall (5290-5306).
//!
//! The parse-shape guards settle why these fixtures emit no calls today: both grammars parse them without an ERROR
//! node, and a `call_expression` carries no `function` field, only its callee as the first named child. The pin reads
//! `getChildByField(node, 'function') || node.namedChild(0)` (5998); the generic port reads named fields only, so the
//! gap is in emission, not in the fixtures.

use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{edges_in, kotlin, swift};
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::{parse_source, ParseEncoding};
use ::shared::EdgeKind;
use ::tree_sitter::Node;

/// For each `call_expression` in source order: whether it has a `function` field, and its first named child's kind.
/// The parse is UTF-16, the encoding the walker extracts from.
fn call_shapes(grammar: ::tree_sitter::Language, source: &str) -> (bool, Vec<(bool, String)>) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&grammar).expect("language");
    let (tree, _) = parse_source(&mut parser, source, ParseEncoding::Utf16).expect("tree");
    let mut shapes = Vec::new();
    collect_calls(tree.root_node(), &mut shapes);
    (tree.root_node().has_error(), shapes)
}

fn collect_calls(node: Node, shapes: &mut Vec<(bool, String)>) {
    if node.kind() == "call_expression" {
        let first = node.named_child(0).map_or_else(String::new, |n| n.kind().to_string());
        shapes.push((node.child_by_field_name("function").is_some(), first));
    }
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i) {
            collect_calls(child, shapes);
        }
    }
}

// Pinned (extractCall 5998): the callee is `function` or else the first named child. Guard on the native parse: a
// Kotlin call parses clean and its callee is the unfielded first child, a simple identifier or a navigation.
#[test]
fn guard_recovery_u3_kotlin_call_callee_is_an_unfielded_first_child() {
    let (has_error, shapes) = call_shapes(kotlin().grammar(), "fun f() { make(); engine.pump.drain() }");
    assert!(!has_error);
    assert_eq!(
        shapes,
        [(false, "simple_identifier".to_string()), (false, "navigation_expression".to_string())]
    );
}

// Pinned (extractCall 5998): the same shape for Swift. A Swift call parses clean, with no `function` field.
#[test]
fn guard_recovery_u3_swift_call_callee_is_an_unfielded_first_child() {
    let (has_error, shapes) = call_shapes(swift().grammar(), "func f() { make(); store.load() }");
    assert!(!has_error);
    assert_eq!(
        shapes,
        [(false, "simple_identifier".to_string()), (false, "navigation_expression".to_string())]
    );
}

// Pinned (extractCall 5998, callee `getChildByField(node,'function') || node.namedChild(0)`): a Kotlin call has no
// function field, so its callee is the first named child, the simple identifier `make`.
#[test]
fn recovery_u3_kotlin_bare_call_names_the_callee_through_its_first_child() {
    let result = extract_checked("src/test.kt", "fun f() { make() }", &kotlin());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make"]);
}

// Pinned (extractCall 6082-6090 and 6124-6126): a Kotlin navigation receiver that is a plain identifier keeps the
// receiver, `engine.drain` (the navigation suffix supplies the method name).
#[test]
fn recovery_u3_kotlin_identifier_navigation_receiver_keeps_the_receiver_name() {
    let result = extract_checked("src/test.kt", "fun f() { engine.drain() }", &kotlin());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["engine.drain"]);
}

// Pinned (extractCall 6192-6210 and 6238, Kotlin): a constructor-call receiver `Foo()` starts with a capitalized type
// and is re-encoded `Foo().bar`; a lowercase instance chain `list.filter()` keeps only the bare method `map`. Each
// inner call is visited on its own after its outer call.
#[test]
fn recovery_u3_kotlin_call_result_receivers_re_encode_only_a_capitalized_head() {
    let result = extract_checked("src/test.kt", "fun f() { Foo().bar(); list.filter().map() }", &kotlin());
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Foo().bar", "Foo", "map", "list.filter"]
    );
}

// Pinned (extractKotlinInfixCall 5297-5301): a `super` left operand and a navigation left operand give the bare
// infix name; only a plain simple identifier other than `this`/`super` is kept as the receiver.
#[test]
fn recovery_u3_kotlin_infix_super_and_navigation_operands_give_the_bare_name() {
    let result = extract_checked("src/test.kt", "fun f() { super bar c; a.b foo c; x baz y }", &kotlin());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["bar", "foo", "x.baz"]);
}

// Pinned (extractCall 5998-6012 callee fallback, Swift): a bare Swift call takes its callee from the first named
// child, the simple identifier `make`.
#[test]
fn recovery_u3_swift_bare_call_names_the_callee_through_its_first_child() {
    let result = extract_checked("src/test.swift", "func f() { make() }", &swift());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make"]);
}

// Pinned (extractCall 6082-6090 and 6124-6126, Swift navigation with a simple identifier receiver): `store.load()`
// keeps the receiver name.
#[test]
fn recovery_u3_swift_identifier_navigation_receiver_keeps_the_receiver_name() {
    let result = extract_checked("src/test.swift", "func f() { store.load() }", &swift());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["store.load"]);
}

// Pinned (extractCall 6192-6210 and 6238, Swift call-result receiver): `Foo.make().draw()` re-encodes the capitalized
// factory as `Foo.make().draw`, and the inner call is visited on its own afterwards.
#[test]
fn recovery_u3_swift_static_factory_result_encodes_the_factory() {
    let result = extract_checked("src/test.swift", "func f() { Foo.make().draw() }", &swift());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Foo.make().draw", "Foo.make"]);
}

// Pinned (extractCall 6210, Kotlin/Swift re-encode only a capitalized head): `list.filter().map()` keeps only the
// bare method `map`, and the inner `list.filter` stays a qualified call.
#[test]
fn recovery_u3_swift_lowercase_call_result_receiver_stays_bare() {
    let result = extract_checked("src/test.swift", "func f() { list.filter().map() }", &swift());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["map", "list.filter"]);
}

// Pinned (extractCall 6011, Swift): `-(a + b)` parses as a call_expression whose first named child is its
// call_suffix (no callee node), and that names no callee. Guard: nothing is emitted today either.
#[test]
fn guard_recovery_u3_swift_operator_on_a_parenthesized_value_names_no_callee() {
    let result = extract_checked("src/test.swift", "func f(a: Int, b: Int) { -(a + b) }", &swift());
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}
