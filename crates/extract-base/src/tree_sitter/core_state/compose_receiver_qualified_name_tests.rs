// codechi:test zit
//! `compose_receiver_qualified_name`: a symbol whose declaration spells its owner, anchored in the enclosing C++
//! namespaces (f2b04c92 tree-sitter.ts:2181-2188).

use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;

fn compose(prefix: &[&str], receiver: &str, name: &str) -> String {
    with_context("fn f() {}", &Config::default(), |ctx, _| {
        ctx.namespace_prefix = prefix.iter().map(|s| s.to_string()).collect();
        ctx.compose_receiver_qualified_name(receiver, name)
    })
}

// tree-sitter.ts:2182-2183: with no enclosing namespace the receiver and name are joined as written.
#[test]
fn without_namespaces_the_receiver_passes_through() {
    assert_eq!(compose(&[], "Widget", "draw"), "Widget::draw");
}

// tree-sitter.ts:2184-2187: a receiver naming no prefix segment gets the whole prefix before it.
#[test]
fn a_receiver_naming_no_namespace_takes_the_whole_prefix() {
    assert_eq!(compose(&["leveldb"], "SkipList", "Node"), "leveldb::SkipList::Node");
}

// tree-sitter.ts:2185-2187: a receiver re-spelling an enclosing namespace is anchored there: only the segments
// before the anchor are prepended.
#[test]
fn a_receiver_respelling_a_namespace_is_anchored_at_it() {
    assert_eq!(compose(&["a", "b"], "b::C", "m"), "a::b::C::m");
}

// tree-sitter.ts:2187: anchored at the first segment, nothing of the prefix is prepended.
#[test]
fn a_receiver_anchored_at_the_outermost_namespace_takes_no_prefix() {
    assert_eq!(compose(&["a", "b"], "a::C", "m"), "a::C::m");
}

// tree-sitter.ts:2185: `indexOf` anchors at the first segment the receiver's head names.
#[test]
fn the_anchor_is_the_first_matching_segment() {
    assert_eq!(compose(&["x", "a", "y", "a"], "a::K", "m"), "x::a::K::m");
}
