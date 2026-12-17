// codechi:test zit
//! Sibling tests for `ts_js_callee_name` (f2b04c92 tree-sitter.ts:681-705, tsJsCalleeName 694) on native TypeScript
//! calls.

use super::ts_js_callee_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "fn(); (fn)(); fn!(); (fn as F)(); (a.b)(); a.b.c(); a[0].b(); f()(); (function(){})(); \
                      handlers[t](); (0, fn)(); import('x'); class K extends B { constructor() { super(); } }";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The callee name of the call written as `call`, with how many bytes past the call's start the name sits.
fn callee(call: &str) -> Option<(String, usize)> {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, "call_expression", call).expect("the fixture writes the call");
        let func = node.child_by_field_name("function").expect("the call has a callee");
        let named = ts_js_callee_name(func, &WalkSource::utf8(SOURCE));
        answer = Some(named.map(|(name, at)| (name, at.start_byte() - node.start_byte())));
    });
    answer.expect("the fixture parsed")
}

fn named(name: &str, offset: usize) -> Option<(String, usize)> {
    Some((name.to_string(), offset))
}

// tree-sitter.ts:701: a plain identifier callee names itself, where it is written.
#[test]
fn an_identifier_callee_names_itself() {
    assert_eq!(callee("fn()"), named("fn", 0));
}

// tree-sitter.ts:695, 681-693: parentheses, `!` and `as` keep the same callee; the name sits inside them.
#[test]
fn a_wrapped_callee_names_the_wrapped_name_where_it_starts() {
    assert_eq!(callee("(fn)()"), named("fn", 1));
    assert_eq!(callee("fn!()"), named("fn", 0));
    assert_eq!(callee("(fn as F)()"), named("fn", 1));
}

// tree-sitter.ts:702-704: a dotted chain keeps its text, also inside parentheses.
#[test]
fn a_dotted_chain_callee_keeps_its_text() {
    assert_eq!(callee("a.b.c()"), named("a.b.c", 0));
    assert_eq!(callee("(a.b)()"), named("a.b", 1));
}

// tree-sitter.ts:704: a member callee that is no identifier chain names nothing.
#[test]
fn a_member_callee_with_a_subscript_names_nothing() {
    assert_eq!(callee("a[0].b()"), None);
}

// tree-sitter.ts:701: `super(...)` and `import(...)` name themselves.
#[test]
fn super_and_import_callees_name_themselves() {
    assert_eq!(callee("super()"), named("super", 0));
    assert_eq!(callee("import('x')"), named("import", 0));
}

// tree-sitter.ts:681-693, 702: a call, a function, a subscript or a sequence callee names nothing.
#[test]
fn a_callee_that_names_nothing_gives_none() {
    assert_eq!(callee("f()()"), None);
    assert_eq!(callee("(function(){})()"), None);
    assert_eq!(callee("handlers[t]()"), None);
    assert_eq!(callee("(0, fn)()"), None);
}
