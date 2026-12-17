// codechi:test zit
//! Sibling tests for `rust_impl_type_name` (f2b04c92 languages/rust.ts:38-72, rustImplTypeName, #1588) on native Rust
//! `impl` items.

use super::rust_impl_type_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "impl Foo {} impl<T> S for Buf<T> {} impl T for m::Foo {} impl<'a> T for &'a mut Bar {} \
                      impl T for (A, B) {} impl T for dyn X {} impl T for *const P {} impl T for u8 {}";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The implementing type's name of the `impl` item written as `item`, read from its `type` field.
fn impl_type(item: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("rust", SOURCE, |root| {
        let node = find_text(root, "impl_item", item).expect("the fixture writes the impl");
        answer = Some(rust_impl_type_name(node.child_by_field_name("type"), &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// rust.ts:56-58: a bare type identifier names the type.
#[test]
fn a_bare_type_names_itself() {
    assert_eq!(impl_type("impl Foo {}").as_deref(), Some("Foo"));
}

// rust.ts:60-61: a generic type is named by its base, never by the trait or the arguments.
#[test]
fn a_generic_type_is_named_by_its_base() {
    assert_eq!(impl_type("impl<T> S for Buf<T> {}").as_deref(), Some("Buf"));
}

// rust.ts:63-65: a scoped path is named by its last segment.
#[test]
fn a_scoped_type_is_named_by_its_last_segment() {
    assert_eq!(impl_type("impl T for m::Foo {}").as_deref(), Some("Foo"));
}

// rust.ts:67-68: a reference type is named by the type it refers to, lifetime and `mut` aside.
#[test]
fn a_reference_type_is_named_by_its_referent() {
    assert_eq!(impl_type("impl<'a> T for &'a mut Bar {}").as_deref(), Some("Bar"));
}

// rust.ts:69-70: a tuple, a `dyn` trait, a raw pointer or a primitive names no single type.
#[test]
fn a_shape_naming_no_single_type_gives_none() {
    assert_eq!(impl_type("impl T for (A, B) {}"), None);
    assert_eq!(impl_type("impl T for dyn X {}"), None);
    assert_eq!(impl_type("impl T for *const P {}"), None);
    assert_eq!(impl_type("impl T for u8 {}"), None);
}

// rust.ts:54: no type node gives none.
#[test]
fn no_node_gives_none() {
    assert_eq!(rust_impl_type_name(None, &WalkSource::utf8(SOURCE)), None);
}
