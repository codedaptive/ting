// codechi:test zit
//! Sibling unit tests of `rust_is_std_wrapper_path`: empty paths and std/alloc/core roots pass; other first segments fail.
//! This checks parsed path spelling, not which declaration a wrapper names or either reader's complete wrapper policy.

use super::rust_is_std_wrapper_path::rust_is_std_wrapper_path;
use super::rust_path_head;

/// Whether the path parsed from `text` by `rust_path_head` passes the shared wrapper-root predicate.
fn root_is_std(text: &str) -> bool {
    let (path, _, _) = rust_path_head(text).expect("the type is written");
    rust_is_std_wrapper_path(&path)
}

/// Bounded wrapper root: a bare `Box<Item>` has an empty path, so the predicate accepts it without resolving its owner.
#[test]
fn bounded_wrapper_root_a_bare_wrapper_is_a_std_root() {
    assert!(root_is_std("Box<Item>"));
}

/// Bounded wrapper root: `std`, `alloc` and `core` pass the root check; each reader separately checks its wrapper list.
#[test]
fn bounded_wrapper_root_std_alloc_and_core_roots_are_std_roots() {
    assert!(root_is_std("std::boxed::Box<Item>"), "std root");
    assert!(root_is_std("alloc::rc::Rc<Item>"), "alloc root");
    assert!(root_is_std("core::pin::Pin<Item>"), "core root");
}

/// Bounded wrapper root: a leading `::` is not a root of its own, so `::std::boxed::Box` is still rooted at std.
#[test]
fn bounded_wrapper_root_a_leading_colon_std_root_is_a_std_root() {
    assert!(root_is_std("::std::boxed::Box<Item>"));
}

/// Bounded wrapper root: the check is on the first segment, so a std root with inner segments is still std-rooted.
#[test]
fn bounded_wrapper_root_a_std_path_with_inner_segments_is_a_std_root() {
    assert!(root_is_std("std::sync::custom::Box<Item>"));
}

/// Bounded wrapper root (project spelling): `crate::custom::Box` starts with `crate`, so the root check rejects it.
#[test]
fn bounded_wrapper_root_a_crate_rooted_wrapper_is_not_a_std_root() {
    assert!(!root_is_std("crate::custom::Box<Item>"));
}

/// Bounded wrapper root (dependency spelling): `vendor::Box` starts with `vendor`, so the root check rejects it.
#[test]
fn bounded_wrapper_root_a_dependency_rooted_wrapper_is_not_a_std_root() {
    assert!(!root_is_std("vendor::Box<Item>"));
}

/// Bounded wrapper root (lookalike): `stdx` and `std_shim` only look like std, so neither is a std root.
#[test]
fn bounded_wrapper_root_a_lookalike_root_is_not_a_std_root() {
    assert!(!root_is_std("stdx::Box<Item>"), "stdx");
    assert!(!root_is_std("std_shim::Box<Item>"), "std_shim");
}
