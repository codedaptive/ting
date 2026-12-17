// codechi:test zit
//! Hand-built inputs for `rust_field_chain_at` (fork rustFieldChainAt, name-matcher.ts:29716-29768).

use super::rust_field_chain_at::rust_field_chain_at;
use crate::rust::scopes::RustScopes;
use std::collections::HashMap;
use std::sync::OnceLock;

fn scopes(code: &str, close: &[(usize, usize)]) -> RustScopes {
    RustScopes {
        code: code.into(),
        line_starts: vec![0],
        fns: vec![],
        impls: vec![],
        close: close.iter().copied().collect::<HashMap<_, _>>(),
        events: vec![],
        open_after: vec![],
        bindings: OnceLock::new(),
    }
}

#[test]
fn zut_paren_chain_range_is_not_a_field_chain() {
    let s = scopes("(1..=12)", &[(0, 7)]);
    assert_eq!(rust_field_chain_at(&s, 0, 8), None);
}

#[test]
fn zut_paren_chain_tuple_is_not_a_field_chain() {
    let s = scopes("(a,\n b)", &[(0, 6)]);
    assert_eq!(rust_field_chain_at(&s, 0, 7), None);
}

#[test]
fn zut_paren_chain_bare_local_has_no_hop_or_type() {
    let s = scopes("(x)", &[(0, 2)]);
    assert_eq!(rust_field_chain_at(&s, 0, 3), None);
}

#[test]
fn zut_paren_chain_field_hop_writes_a_typed_root() {
    let s = scopes("(self.inner)", &[(0, 11)]);
    assert_eq!(rust_field_chain_at(&s, 0, 12), Some((12, 0, true)));
}

#[test]
fn zut_paren_chain_borrowed_field_hop_is_accepted() {
    let s = scopes("(&self.inner)", &[(0, 12)]);
    assert_eq!(rust_field_chain_at(&s, 0, 13), Some((13, 0, true)));
}

#[test]
fn zut_paren_chain_mut_borrowed_field_hop_is_accepted() {
    let s = scopes("(&mut self.inner)", &[(0, 16)]);
    assert_eq!(rust_field_chain_at(&s, 0, 17), Some((17, 0, true)));
}

#[test]
fn zut_paren_chain_struct_literal_is_typed() {
    let s = scopes("(Foo { x: 1 })", &[(0, 13), (5, 12)]);
    assert_eq!(rust_field_chain_at(&s, 0, 14), Some((14, 0, true)));
}

#[test]
fn zut_paren_chain_must_close_before_limit() {
    let s = scopes("(self.inner)", &[(0, 11)]);
    assert_eq!(rust_field_chain_at(&s, 0, 11), None);
}

#[test]
fn zut_paren_chain_inner_must_end_at_close() {
    let s = scopes("(self.inner + x)", &[(0, 15)]);
    assert_eq!(rust_field_chain_at(&s, 0, 16), None);
}

#[test]
fn zut_paren_chain_qualified_literal_is_typed() {
    let s = scopes("A::B {}", &[(5, 6)]);
    assert_eq!(rust_field_chain_at(&s, 0, 7), Some((7, 0, true)));
}

#[test]
fn zut_paren_chain_generic_literal_is_typed() {
    let s = scopes("X::<T> {}", &[(7, 8)]);
    assert_eq!(rust_field_chain_at(&s, 0, 9), Some((9, 0, true)));
}

#[test]
fn zut_paren_chain_lowercase_root_counts_field_and_numeric_hops() {
    let s = scopes("self.inner.0", &[]);
    assert_eq!(rust_field_chain_at(&s, 0, 12), Some((12, 2, false)));
}

#[test]
fn zut_paren_chain_uppercase_path_value_is_unread() {
    let s = scopes("A::B", &[]);
    assert_eq!(rust_field_chain_at(&s, 0, 4), None);
}

#[test]
fn zut_paren_chain_stops_before_range() {
    let s = scopes("x.field..end", &[]);
    assert_eq!(rust_field_chain_at(&s, 0, 12), Some((7, 1, false)));
}

#[test]
fn zut_paren_chain_stops_before_await() {
    let s = scopes("x.field.await", &[]);
    assert_eq!(rust_field_chain_at(&s, 0, 13), Some((7, 1, false)));
}

#[test]
fn zut_paren_chain_stops_before_method_call() {
    let s = scopes("x.field.get()", &[(11, 12)]);
    assert_eq!(rust_field_chain_at(&s, 0, 13), Some((7, 1, false)));
}
