// codechi:test zit
//! Sibling unit tests of `rust_impl_at`: the impl or trait body that strictly holds an offset. An offset in a free
//! function, or on the struct declared before the impl, is in no impl body.

use super::rust_impl_at::rust_impl_at;
use crate::rust::scopes::read_rust_scopes;

const IMPL_SRC: &str = "struct A;\nimpl A {\n    fn f() {}\n}\nfn g() {}\n";

#[test]
fn an_offset_inside_an_impl_body_is_in_that_impl() {
    let scopes = read_rust_scopes(IMPL_SRC);
    let at = IMPL_SRC.find("fn f").expect("the method is written");
    assert!(rust_impl_at(&scopes, at).is_some());
}

/// Enhanced control: a free function after the impl is in no impl body, so a receiver there reads no impl's `self`.
#[test]
fn an_offset_in_a_free_function_is_in_no_impl() {
    let scopes = read_rust_scopes(IMPL_SRC);
    let at = IMPL_SRC.find("fn g").expect("the function is written");
    assert!(rust_impl_at(&scopes, at).is_none());
}

#[test]
fn an_offset_on_the_struct_before_the_impl_is_in_no_impl() {
    let scopes = read_rust_scopes(IMPL_SRC);
    let at = IMPL_SRC.find("struct").expect("the struct is written");
    assert!(rust_impl_at(&scopes, at).is_none());
}

#[test]
fn an_offset_inside_a_trait_body_is_in_that_trait() {
    let src = "trait T {\n    fn m(&self);\n}\n";
    let scopes = read_rust_scopes(src);
    let at = src.find("fn m").expect("the method is written");
    assert!(rust_impl_at(&scopes, at).is_some());
}
