// codechi:test zut
//! Sibling tests for `strip_rust_turbofish` (f2b04c92 tree-sitter.ts:530-555, stripRustTurbofish 537).

use super::strip_rust_turbofish;

// tree-sitter.ts:530-532: a turbofish on the type segment is dropped, `Vec::<u8>::new` calls `Vec::new`.
#[test]
fn a_turbofish_inside_the_path_is_dropped() {
    assert_eq!(strip_rust_turbofish("Vec::<u8>::new"), "Vec::new");
}

// tree-sitter.ts:530-532: a trailing turbofish is dropped, `Store::with_capacity::<u8>` calls `Store::with_capacity`.
#[test]
fn a_trailing_turbofish_is_dropped() {
    assert_eq!(strip_rust_turbofish("Store::with_capacity::<u8>"), "Store::with_capacity");
}

// tree-sitter.ts:544-546: the type arguments' brackets nest.
#[test]
fn nested_type_arguments_are_dropped_whole() {
    assert_eq!(strip_rust_turbofish("Into::<Vec<Vec<u8>>>::into"), "Into::into");
}

// tree-sitter.ts:546: the `>` of a `->` closes nothing.
#[test]
fn an_arrow_inside_the_arguments_closes_nothing() {
    assert_eq!(strip_rust_turbofish("call::<fn() -> u8>"), "call");
}

// tree-sitter.ts:538: a path with no `::<` is unchanged, including plain generic brackets.
#[test]
fn a_path_without_a_turbofish_is_unchanged() {
    assert_eq!(strip_rust_turbofish("Foo::bar"), "Foo::bar");
    assert_eq!(strip_rust_turbofish("Vec<u8>"), "Vec<u8>");
}

// tree-sitter.ts:539-553: every turbofish in the path is dropped.
#[test]
fn every_turbofish_in_the_path_is_dropped() {
    assert_eq!(strip_rust_turbofish("a::<T>::b::<U>"), "a::b");
}
