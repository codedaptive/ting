// codechi:test rit
//! Sibling unit tests of `rust_impl_self_items`: the items an impl header names as its self type, for a method inside it. A
//! reference impl (`impl Trait for &Thing`) names no owned type, so its methods have no self items.

use super::rust_impl_self_items::rust_impl_self_items;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::shared::Node;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_inherent_impl_names_its_self_type_items() {
    let src =
        "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let items = rust_impl_self_items(&get, cx).expect("the impl's self items");
    assert!(
        items
            .iter()
            .any(|n| n.name == "Thing" && n.kind == NodeKind::Struct),
        "{:?}",
        items.iter().map(|n| n.name.clone()).collect::<Vec<_>>()
    );
}

/// Enhanced control (reference impl): `impl Show for &'a Thing` implements for a reference, so it names no owned type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reference_impl_names_no_owned_type() {
    let src = "pub trait Show {}\npub struct Thing;\nimpl<'a> Show for &'a Thing {\n    fn get(&self) -> u8 {\n        1\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    assert!(rust_impl_self_items(&get, cx).is_none());
}

/// Whether the self items of the one `open` in `src` include a struct named `name`.
fn open_names_struct(src: &str, name: &str) -> bool {
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let open = declared(&ctx, "src/lib.rs", "open");
    rust_impl_self_items(&open, cx).is_some_and(|items| {
        items
            .iter()
            .any(|n| n.name == name && n.kind == NodeKind::Struct)
    })
}

/// Where substring: `Somewhere` is a name, not a `where` clause, so the bare self type keeps its whole name.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_bare_self_name_containing_where_names_its_struct() {
    let src = "pub struct Somewhere;\nimpl Somewhere {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(open_names_struct(src, "Somewhere"));
}

/// Where substring: a path self type whose last name contains `where` keeps the whole name.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_path_self_name_containing_where_names_its_struct() {
    let src = "pub struct Somewhere;\nimpl crate::Somewhere {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(open_names_struct(src, "Somewhere"));
}

/// Control (path self type without `where`): `crate::Holder` names its struct, so the path walk itself works.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_path_self_name_without_where_names_its_struct_control() {
    let src = "pub struct Holder;\nimpl crate::Holder {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(open_names_struct(src, "Holder"));
}

/// Control (bare self type without `where`): `Holder` names its struct.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_bare_self_name_without_where_names_its_struct_control() {
    let src =
        "pub struct Holder;\nimpl Holder {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(open_names_struct(src, "Holder"));
}

/// The items `rust_impl_self_items` gives the impl method `make` of `src`: the greatest-line `make`, past the trait's own
/// declaration if it writes one.
fn make_items(src: &str) -> Option<Vec<Node>> {
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let make = ctx
        .get_nodes_in_file("src/lib.rs")
        .into_iter()
        .filter(|n| n.name == "make" && n.kind == NodeKind::Method)
        .max_by_key(|n| n.start_line)
        .expect("the impl's make");
    rust_impl_self_items(&make, cx)
}

/// Whether `items` include a struct named `name`.
fn includes_struct(items: Option<Vec<Node>>, name: &str) -> bool {
    items.is_some_and(|items| {
        items
            .iter()
            .any(|n| n.name == name && n.kind == NodeKind::Struct)
    })
}

/// Retry (B1 ownership, newline after `for`): the impl's self type is `Cache`, so its method's self items name `Cache`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_trait_impl_for_then_newline_owns_its_self_items() {
    let src = "pub struct Cache;\npub trait Make {}\nimpl Make for\nCache {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Cache"));
}

/// Retry (B1 ownership, whitespace before `for`): `impl Make\nfor Cache` names `Cache`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_newline_before_for_owns_its_self_items() {
    let src = "pub struct Cache;\npub trait Make {}\nimpl Make\nfor Cache {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Cache"));
}

/// Retry (B1 ownership, tab): `impl Make for\tCache` names `Cache`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_trait_impl_for_then_tab_owns_its_self_items() {
    let src = "pub struct Cache;\npub trait Make {}\nimpl Make for\tCache {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Cache"));
}

/// Retry control (double space): `impl Make  for Cache` already names `Cache`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_double_spaced_trait_impl_owns_its_self_items_control() {
    let src = "pub struct Cache;\npub trait Make {}\nimpl Make  for Cache {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Cache"));
}

/// Retry control (Somewhere after `for`): a self name containing `where` names its struct.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_somewhere_trait_impl_owns_its_self_items_control() {
    let src = "pub struct Somewhere;\npub trait Make {}\nimpl Make for Somewhere {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Somewhere"));
}

/// Retry control (real where clause): `impl<T> Make for Cache<T> where T: Clone` names `Cache`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_generic_trait_impl_with_a_where_clause_owns_its_self_items_control() {
    let src = "pub struct Cache<T>(pub T);\npub trait Make {}\nimpl<T> Make for Cache<T> where T: Clone {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(includes_struct(make_items(src), "Cache"));
}

/// Retry control (reference impl): `impl Make for &Cache` names no owned type, on the fork's `for\s+` too.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_reference_trait_impl_names_no_owned_items_control() {
    let src = "pub struct Cache;\npub trait Make {}\nimpl Make for &Cache {\n    fn make(&self) -> u8 {\n        1\n    }\n}\n";
    assert!(make_items(src).is_none());
}
