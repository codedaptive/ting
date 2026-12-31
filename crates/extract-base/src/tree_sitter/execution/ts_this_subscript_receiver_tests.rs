// codechi:test zit
//! Sibling tests for `ts_this_subscript_receiver` (f2b04c92 tree-sitter.ts:718-737, tsThisSubscriptReceiver 724) on
//! native TypeScript receivers.

use super::ts_this_subscript_receiver;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "class A { m() { this.items[0].go(); this.#q[k].go(); this['svc'].go(); this[k].go(); \
                      this['a-b'].go(); (this.list)[0].go(); this.a.b[0].go(); this.items.go(); } } foo[0].go();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn receiver(kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the receiver");
        answer = Some(ts_this_subscript_receiver(node, &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

fn subscript(text: &str) -> Option<String> {
    receiver("subscript_expression", text)
}

// tree-sitter.ts:733-736: an element of a field of the enclosing class is `this.<field>[]`.
#[test]
fn an_element_of_a_this_field_is_the_field_element() {
    assert_eq!(subscript("this.items[0]").as_deref(), Some("this.items[]"));
}

// tree-sitter.ts:735 (THIS_FIELD_PROPERTY_TYPES): an ES private field is a field too, its `#` kept.
#[test]
fn an_element_of_a_private_field_keeps_its_hash() {
    assert_eq!(subscript("this.#q[k]").as_deref(), Some("this.#q[]"));
}

// tree-sitter.ts:729-731: `this['svc']` is the field `svc` itself.
#[test]
fn a_string_key_on_this_names_the_field() {
    assert_eq!(subscript("this['svc']").as_deref(), Some("this.svc"));
}

// tree-sitter.ts:730-731 (quotedIdentifier): a computed key or a key that is no identifier names nothing.
#[test]
fn a_computed_or_non_identifier_key_on_this_gives_none() {
    assert_eq!(subscript("this[k]"), None);
    assert_eq!(subscript("this['a-b']"), None);
}

// tree-sitter.ts:728: the subscripted object is peeled of parentheses first.
#[test]
fn a_parenthesized_this_field_is_peeled() {
    assert_eq!(subscript("(this.list)[0]").as_deref(), Some("this.list[]"));
}

// tree-sitter.ts:733: only a field directly on `this` counts; a deeper chain or another object gives none.
#[test]
fn a_deeper_chain_or_another_object_gives_none() {
    assert_eq!(subscript("this.a.b[0]"), None);
    assert_eq!(subscript("foo[0]"), None);
}

// tree-sitter.ts:725: a receiver that is no subscript gives none.
#[test]
fn a_receiver_that_is_no_subscript_gives_none() {
    assert_eq!(receiver("member_expression", "this.items"), None);
}
