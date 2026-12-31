// codechi:test rit
//! `extract_ruby_call` run on native Ruby calls from inside a real extraction (f2b04c92 tree-sitter.ts:5582-5639,
//! isRubyConstantPath 332-337). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.extract_ruby_call(find(node, "call").expect("call"));
        true
    }
}

/// The references one call statement emits, as (kind, name, column).
fn refs(statement: &str) -> Vec<(EdgeKind, String, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("ruby", Language::Ruby) };
    let result: ExtractionResult = extract_tree_sitter("src/probe.rb", &format!("{statement}\n"), &native);
    result
        .unresolved_references
        .iter()
        .filter_map(|r| match r.reference_kind {
            ReferenceKind::Edge(kind) => Some((kind, r.reference_name.clone(), r.column)),
            _ => None,
        })
        .collect()
}

fn edge(kind: EdgeKind, name: &str, column: u32) -> (EdgeKind, String, u32) {
    (kind, name.to_string(), column)
}

// Pinned (tree-sitter.ts:5615-5622): a value receiver calls `receiver.method`, at the call.
#[test]
fn value_receiver_calls_receiver_dot_method() {
    assert_eq!(refs("lg.log(1)"), [edge(EdgeKind::Calls, "lg.log", 0)]);
}

// Pinned (tree-sitter.ts:5598-5601): a bare call is the method name.
#[test]
fn bare_call_is_the_method_name() {
    assert_eq!(refs("foo(1)"), [edge(EdgeKind::Calls, "foo", 0)]);
}

// Pinned (tree-sitter.ts:5606-5614): `Foo.new` and `Billing::Card.new` instantiate the class, by its last segment.
#[test]
fn new_on_a_class_instantiates_it() {
    assert_eq!(refs("Foo.new"), [edge(EdgeKind::Instantiates, "Foo", 0)]);
    assert_eq!(refs("Billing::Card.new"), [edge(EdgeKind::Instantiates, "Card", 0)]);
}

// Pinned (tree-sitter.ts:5606-5614): `new` on a lowercase receiver is an ordinary call.
#[test]
fn new_on_a_value_is_a_call() {
    assert_eq!(refs("x.new"), [edge(EdgeKind::Calls, "x.new", 0)]);
}

// Pinned (tree-sitter.ts:5615-5622): `self` and `super` receivers call the bare method and reference nothing.
#[test]
fn self_receiver_calls_the_bare_method() {
    assert_eq!(refs("self.run"), [edge(EdgeKind::Calls, "run", 0)]);
}

// Pinned (tree-sitter.ts:5631-5638, 332-337): a constant or constant path receiver is also referenced, at the
// receiver.
#[test]
fn constant_receiver_is_also_referenced() {
    assert_eq!(refs("x = Foo.bar"), [edge(EdgeKind::Calls, "Foo.bar", 4), edge(EdgeKind::References, "Foo", 4)]);
    let found = refs("Billing::ChargeCard.call");
    let path = "Billing::ChargeCard";
    assert_eq!(found, [edge(EdgeKind::Calls, "Billing::ChargeCard.call", 0), edge(EdgeKind::References, path, 0)]);
    assert_eq!(refs("::Foo.call"), [edge(EdgeKind::Calls, "::Foo.call", 0), edge(EdgeKind::References, "::Foo", 0)]);
}

// Pinned (tree-sitter.ts:332-337): a path through a value names no constant.
#[test]
fn value_scoped_path_is_not_referenced() {
    assert_eq!(refs("obj::Thing.call"), [edge(EdgeKind::Calls, "obj::Thing.call", 0)]);
}
