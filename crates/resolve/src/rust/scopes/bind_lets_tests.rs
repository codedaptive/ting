// codechi:test zit
use std::collections::HashMap;

use super::bind_lets::bind_lets;
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_kind::RustBindingKind;

fn lets(code: &str) -> HashMap<String, Vec<super::rust_binding::RustBinding>> {
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_lets(&s, &mut out);
    out
}

#[test]
fn a_let_is_visible_from_its_statement_end_to_its_block_end() {
    let code = "fn f() { let take = crate::a::take; take(); }";
    let out = lets(code);
    let take = &out["take"][0];
    assert_eq!(take.kind, RustBindingKind::Let);
    assert_eq!(&code[take.from..take.to], " take(); ");
    assert_eq!(take.init.as_deref(), Some("crate::a::take"));
}

#[test]
fn a_typed_let_keeps_its_type_and_no_init() {
    let out = lets("fn f() { let take: fn() = { noop }; }");
    let take = &out["take"][0];
    assert_eq!((take.ty.as_deref(), take.init.as_deref()), (Some("fn()"), None));
}

#[test]
fn an_if_let_binds_through_its_body_only() {
    let code = "fn f(v: Option<u8>) { if let Some(take) = v { take; } take; }";
    let out = lets(code);
    let take = &out["take"][0];
    assert_eq!(take.kind, RustBindingKind::Cond);
    assert_eq!(&code[take.from..take.to], "{ take; ");
    assert_eq!(take.scrutinee.as_deref(), Some("v"));
}

#[test]
fn a_let_else_is_visible_after_its_else_block() {
    let code = "fn f() { let Some(x) = g() else { return; }; x; }";
    let out = lets(code);
    let x = &out["x"][0];
    assert_eq!(&code[x.from..x.to], " x; ");
    assert_eq!(x.scrutinee.as_deref(), Some("g()"));
}
