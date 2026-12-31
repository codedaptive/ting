// codechi:test zit
//! Sibling tests for `rust_receiver_chain` (f2b04c92 tree-sitter.ts:558-594, rustReceiverChain 570) on native Rust
//! receivers.

use super::rust_receiver_chain;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "fn f() { self.services.store.put(); self.store().put(); vis.map.get(); self.0.run(); \
                      x.get::<u8>(1).len(); Foo::new().a.b(); (a).b(); a?.b.c(); self.0(); r#a.b.c(); self.m(); }";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text, source))
}

/// The chain `rust_receiver_chain` reads off the receiver of `kind` written as `text` in `source`.
fn chain_in(source: &str, kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("rust", source, |root| {
        let node = find_text(root, kind, text, source).expect("the fixture writes the receiver");
        answer = Some(rust_receiver_chain(node, &WalkSource::utf8(source)));
    });
    answer.expect("the fixture parsed")
}

fn chain(kind: &str, text: &str) -> Option<String> {
    chain_in(SOURCE, kind, text)
}

/// `r.f1.….fN`, a receiver of `fields` field links on the name `r`.
fn field_chain(fields: usize) -> String {
    (1..=fields).fold("r".to_string(), |chain, i| format!("{chain}.f{i}"))
}

// tree-sitter.ts:586-591: each field link is kept by its name, rooted at `self`.
#[test]
fn a_field_chain_on_self_is_kept() {
    let kept = chain("field_expression", "self.services.store");
    assert_eq!(kept.as_deref(), Some("self.services.store"));
}

// tree-sitter.ts:574-577: a chain rooted at a name is kept as well as one rooted at `self`.
#[test]
fn a_field_chain_on_a_name_is_kept() {
    assert_eq!(chain("field_expression", "vis.map").as_deref(), Some("vis.map"));
}

// tree-sitter.ts:581-590: a call link is kept as `name()`, its arguments dropped.
#[test]
fn a_call_link_is_kept_with_empty_parentheses() {
    assert_eq!(chain("call_expression", "self.store()").as_deref(), Some("self.store()"));
}

// tree-sitter.ts:583: a call's turbofish is no part of its name.
#[test]
fn a_turbofish_call_link_drops_its_type_arguments() {
    assert_eq!(chain("call_expression", "x.get::<u8>(1)").as_deref(), Some("x.get()"));
}

// tree-sitter.ts:589: a tuple index is a field link; a call through an index is not.
#[test]
fn a_tuple_index_is_a_field_link_but_not_a_call_link() {
    assert_eq!(chain("field_expression", "self.0").as_deref(), Some("self.0"));
    assert_eq!(chain("call_expression", "self.0()"), None);
}

// tree-sitter.ts:576: `self` alone has no links and is no chain.
#[test]
fn a_bare_root_is_no_chain() {
    assert_eq!(chain("self", "self"), None);
}

// tree-sitter.ts:576: a root that is no word name, a raw identifier `r#a`, is no chain.
#[test]
fn a_raw_identifier_root_is_no_chain() {
    assert_eq!(chain("field_expression", "r#a.b"), None);
}

// tree-sitter.ts:586 (a path's call, parentheses, `?`): any link that is no field or method call ends the chain.
#[test]
fn a_path_call_parenthesis_or_try_is_no_chain() {
    assert_eq!(chain("call_expression", "Foo::new()"), None);
    assert_eq!(chain("field_expression", "Foo::new().a"), None);
    assert_eq!(chain("parenthesized_expression", "(a)"), None);
    assert_eq!(chain("field_expression", "a?.b"), None);
}

// tree-sitter.ts:558, 573, 593 (RUST_RECEIVER_CHAIN_MAX_LINKS = 16): sixteen links are kept, seventeen are not.
#[test]
fn a_chain_is_kept_up_to_sixteen_links() {
    let sixteen = field_chain(16);
    let source = format!("fn f() {{ {sixteen}.m(); }}");
    assert_eq!(chain_in(&source, "field_expression", &sixteen).as_deref(), Some(sixteen.as_str()));
    let seventeen = field_chain(17);
    let source = format!("fn f() {{ {seventeen}.m(); }}");
    assert_eq!(chain_in(&source, "field_expression", &seventeen), None);
}
