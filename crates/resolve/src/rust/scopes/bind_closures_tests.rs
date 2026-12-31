// codechi:test zit
use std::collections::HashMap;

use super::bind_closures::bind_closures;
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_kind::RustBindingKind;

#[test]
fn function_parameters_are_visible_in_the_body() {
    let code = "fn f(take: fn(), n: u8) { take(); }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_closures(&s, &mut out);
    let take = &out["take"][0];
    assert_eq!(take.kind, RustBindingKind::Param);
    assert_eq!((take.from, take.to), (24, 34));
    assert_eq!(out["n"][0].ty.as_deref(), Some("u8"));
}

#[test]
fn a_closure_parameter_is_visible_in_its_body_alone() {
    let code = "fn g() { let _ = |take: fn()| take(); other(); }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_closures(&s, &mut out);
    let take = &out["take"][0];
    assert_eq!(take.kind, RustBindingKind::Closure);
    assert_eq!(&code[take.from..take.to], " take()");
}

#[test]
fn an_or_and_an_empty_closure_bind_nothing() {
    let code = "fn h(a: u8) { let x = a | 1; let c = || a; }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_closures(&s, &mut out);
    assert_eq!(out.keys().collect::<Vec<_>>(), ["a"]);
}
