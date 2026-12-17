// codechi:test zit
use std::collections::HashMap;

use super::bind_param::bind_param;
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_kind::RustBindingKind;

#[test]
fn a_named_parameter_keeps_its_type() {
    let code = "mut opts: Options<u8>";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_param(&s, (0, code.len()), RustBindingKind::Param, (30, 40), &mut out);
    let b = &out["opts"][0];
    assert_eq!((b.at, b.ty.as_deref()), (4, Some("Options<u8>")));
}

#[test]
fn a_destructured_parameter_binds_its_names_and_self_binds_nothing() {
    let code = "(take, _): (fn(), i32)";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_param(&s, (0, code.len()), RustBindingKind::Param, (0, 1), &mut out);
    assert!(out.contains_key("take"));
    assert_eq!(out["take"][0].ty, None);
    let s = read_rust_scopes("&self");
    let mut out = HashMap::new();
    bind_param(&s, (0, 5), RustBindingKind::Param, (0, 1), &mut out);
    assert!(out.is_empty());
}
