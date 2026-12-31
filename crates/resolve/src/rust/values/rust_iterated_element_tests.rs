// codechi:test rit
//! Sibling unit tests of `rust_iterated_element`: a collection's items, through the std adapters that keep or project them
//! (`iter`, `enumerate`, `keys`, `values`). A map yields its pairs, a non-collection and an adapter outside the list have
//! no element.

use super::rust_binding_type::rust_binding_type;
use super::rust_iterated_element::rust_iterated_element;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::rust_binding_at;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "use std::collections::HashMap;\npub struct Inner;\npub struct Key;\npub struct Val;\nfn f(v: Vec<Inner>, m: HashMap<Key, Val>, x: Inner) {\n    let _last = 0;\n}\n";

/// The element of `iter` at the body's `let _last` of `src`, as its written text.
fn element_in(src: &str, iter: &str) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = src.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        src,
        "let _last",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    rust_iterated_element(iter, at, &scopes, &r, cx, 0).map(|w| w.text)
}

/// The element of `iter` in the shared fixture `SRC`.
fn element_of(iter: &str) -> Option<String> {
    element_in(SRC, iter)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_vec_yields_its_items() {
    assert_eq!(element_of("v").as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_iter_adapter_keeps_the_items() {
    assert_eq!(element_of("v.iter()").as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn enumerate_numbers_each_item() {
    assert_eq!(
        element_of("v.iter().enumerate()").as_deref(),
        Some("(usize, Inner)")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_map_keys_yields_its_key_type() {
    assert_eq!(element_of("m.keys()").as_deref(), Some("Key"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_map_values_yields_its_value_type() {
    assert_eq!(element_of("m.values()").as_deref(), Some("Val"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_map_iter_yields_its_pairs() {
    assert_eq!(element_of("m.iter()").as_deref(), Some("(Key, Val)"));
}

/// Enhanced control (adapter outside the list): `len` is not an iterator adapter, so it carries no element.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_adapter_outside_the_list_has_no_element() {
    assert_eq!(element_of("v.len()"), None);
}

/// Enhanced control (non-collection): a single struct value has no items to iterate.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_non_collection_has_no_element() {
    assert_eq!(element_of("x"), None);
}

/// Control (std collection): with no project type named `Vec`, the std `Vec` yields its items.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_std_vec_without_a_project_vec_yields_its_items_control() {
    assert_eq!(element_of("v").as_deref(), Some("Inner"));
}

/// Project collection: a project's own `Vec<T>` is not std's, so the fork declines to infer an item for a
/// binding of it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_project_vec_declines_an_inferred_item() {
    let src = "pub struct Vec<T>(pub T);\nimpl<T> Vec<T> {\n    pub fn spurious(&self) -> u8 {\n        1\n    }\n}\npub struct Inner;\nfn f(v: Vec<Inner>) {\n    let _last = 0;\n}\n";
    assert_eq!(element_in(src, "v"), None);
}

/// Project collection: a project's own `HashMap<K, V>` is not std's, so `iter` infers no pair.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_project_hashmap_declines_an_inferred_pair() {
    let src = "pub struct HashMap<K, V>(pub K, pub V);\nimpl<K, V> HashMap<K, V> {\n    pub fn spurious(&self) -> u8 {\n        1\n    }\n}\npub struct Key;\npub struct Val;\nfn f(m: HashMap<Key, Val>) {\n    let _last = 0;\n}\n";
    assert_eq!(element_in(src, "m.iter()"), None);
}

/// The element of `iter` where the body's parameter `v` is written as `ty`, read at the body's `let _last`.
fn element_typed(ty: &str, iter: &str) -> Option<String> {
    let src = format!("pub struct Inner;\nfn f(v: {ty}) {{\n    let _last = 0;\n}}\n");
    element_in(&src, iter)
}

/// The type of the `for` binding `i` over the parameter `v`, written as `ty`, as the body reads it at `let _c`.
fn loop_binding_type(ty: &str) -> Option<String> {
    let src = format!(
        "pub struct Inner;\nfn f(v: {ty}) {{\n    for i in v {{\n        let _c = i;\n    }}\n}}\n"
    );
    let ctx = rust_project(&[("src/lib.rs", src.as_str())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = src.find("let _c").expect("the body is written");
    let (binding, _) = rust_binding_at(&scopes, "i", at).expect("the binding is in scope");
    let r = source_ref(
        &src,
        "let _c",
        "i",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    rust_binding_type(binding, &scopes, &r, cx, 0).map(|w| w.text)
}

/// Bare-wrapper control: `Box<Vec<Inner>>` is peeled by spelling, without resolving `Box`, so its `Vec` yields `Inner`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_bare_box_of_a_vec_yields_its_item_control() {
    assert_eq!(
        element_typed("Box<Vec<Inner>>", "v").as_deref(),
        Some("Inner")
    );
}

/// Bounded wrapper control (std root): `std::boxed::Box` is the std pointer, so its `Vec` yields `Inner`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_std_qualified_box_of_a_vec_yields_its_item_control() {
    assert_eq!(
        element_typed("std::boxed::Box<Vec<Inner>>", "v").as_deref(),
        Some("Inner")
    );
}

/// Bounded wrapper (project root): `crate::custom::Box` is the project's own type, not std's pointer, so a loop over it
/// has no element. The fork's item loop peels only bare or std/alloc/core roots, then finds no std collection named `Box`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_crate_qualified_box_of_a_vec_has_no_element() {
    assert_eq!(element_typed("crate::custom::Box<Vec<Inner>>", "v"), None);
}

/// Bounded wrapper (dependency root): `vendor::Box` is a dependency's type, not std's pointer, so it has no element.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_vendor_rooted_box_of_a_vec_has_no_element() {
    assert_eq!(element_typed("vendor::Box<Vec<Inner>>", "v"), None);
}

/// Bounded wrapper control (for binding over a bare pointer): a `for` over a bare `Box<Vec<Inner>>` binds `Inner`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_for_binding_over_a_bare_box_binds_the_item_control() {
    assert_eq!(
        loop_binding_type("Box<Vec<Inner>>").as_deref(),
        Some("Inner")
    );
}

/// Bounded wrapper (for binding over a project root): a `for` binding over `crate::custom::Box<Vec<Inner>>` has no type,
/// the same as the loop over it does.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_for_binding_over_a_crate_box_has_no_type() {
    assert_eq!(loop_binding_type("crate::custom::Box<Vec<Inner>>"), None);
}

/// Bounded wrapper control (alloc root): `alloc::boxed::Box` is the std pointer, so its `Vec` yields `Inner`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_an_alloc_qualified_box_of_a_vec_yields_its_item_control() {
    assert_eq!(
        element_typed("alloc::boxed::Box<Vec<Inner>>", "v").as_deref(),
        Some("Inner")
    );
}

/// Bounded wrapper control (core root): `core::cell::Ref` is a std pointer, and its lifetime argument is skipped, so its
/// `Vec` yields `Inner`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_core_qualified_ref_skips_its_lifetime_and_yields_its_item_control() {
    assert_eq!(
        element_typed("core::cell::Ref<'_, Vec<Inner>>", "v").as_deref(),
        Some("Inner")
    );
}

/// Bounded wrapper (leading `::`): the fork's item loop matches a pointer only from a bare or std/alloc/core root, with no
/// leading `::`, so `::std::boxed::Box<Vec<Inner>>` is not peeled and has no inferred element.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_leading_colon_std_box_of_a_vec_has_no_element() {
    assert_eq!(element_typed("::std::boxed::Box<Vec<Inner>>", "v"), None);
}

/// Bounded wrapper control (Pin is not a loop pointer): the fork's loop table omits `Pin`, so a `Pin<Vec<Inner>>` has no
/// element. A shared root helper must not widen the loop's wrapper set to the typed reader's.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_pin_of_a_vec_has_no_element_control() {
    assert_eq!(element_typed("Pin<Vec<Inner>>", "v"), None);
}

/// Bounded wrapper control (ManuallyDrop is not a loop pointer): the fork's loop table omits `ManuallyDrop`, so it has no
/// element.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn bounded_wrapper_loop_a_manually_drop_of_a_vec_has_no_element_control() {
    assert_eq!(element_typed("ManuallyDrop<Vec<Inner>>", "v"), None);
}
