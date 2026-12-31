// codechi:test rit
//! Sibling unit tests of `rust_trait_methods`: a trait's own declaration of a method, else the same found through its
//! supertraits (the header's `: Base` read at the trait's line), walked at most four hops. A method none of them declares is
//! not found.

use super::rust_trait_methods::rust_trait_methods;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub trait Base {\n    fn area(&self) -> u8;\n}\npub trait Shape: Base {\n    fn name(&self) -> u8;\n}\npub trait Deep: Shape {\n    fn depth(&self) -> u8;\n}\n";

fn trait_named(ctx: &MemoryContext, name: &str) -> Node {
    ctx.get_nodes_in_file("src/lib.rs")
        .into_iter()
        .find(|n| n.kind == NodeKind::Trait && n.name == name)
        .unwrap_or_else(|| panic!("no trait {name}"))
}

fn call(method: &str) -> UnresolvedRef {
    source_ref(
        SRC,
        "pub trait Base",
        method,
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    )
}

/// The qualified names of the declarations `traits` (named in `SRC`) give `method`, walked at `depth`.
fn found(traits: &[&str], method: &str, depth: usize) -> Vec<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let nodes: Vec<Node> = traits.iter().map(|t| trait_named(&ctx, t)).collect();
    let r = call(method);
    rust_trait_methods(&nodes, method, &r, cx, depth)
        .into_iter()
        .map(|n| n.qualified_name)
        .collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_traits_own_declaration_is_found() {
    assert_eq!(found(&["Base"], "area", 0), vec!["Base::area".to_string()]);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_supertrait_declaration_is_found_through_the_trait_that_names_it() {
    assert_eq!(found(&["Shape"], "area", 0), vec!["Base::area".to_string()]);
}

/// Enhanced control (reach): from `Deep`, `Base` is two supertrait hops up, and its declaration is found at the start.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_walk_from_the_deepest_trait_reaches_the_base_two_hops_up() {
    assert_eq!(found(&["Deep"], "area", 0), vec!["Base::area".to_string()]);
}

/// Enhanced control (hop bound): a walk already at the four-hop bound looks in no trait, so `Base`'s declaration, two
/// hops away from `Deep`, is not reached.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_walk_at_the_hop_bound_reaches_no_supertrait() {
    assert!(found(&["Deep"], "area", 4).is_empty());
}

/// Enhanced control (undeclared): a method no trait in the chain declares is not found.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_no_trait_in_the_chain_declares_is_not_found() {
    assert!(found(&["Deep"], "missing", 0).is_empty());
}
