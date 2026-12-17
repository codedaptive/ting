// codechi:test zit
use super::read_rust_bindings::read_rust_bindings;
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_kind::RustBindingKind;

#[test]
fn every_pass_contributes_its_bindings() {
    let code = "fn f(a: u8) { let b = 1; for c in v {} match w { Some(d) => {} _ => {} } if let Some(e) = x {} }";
    let s = read_rust_scopes(code);
    let all = read_rust_bindings(&s);
    let kind = |n: &str| all[n][0].kind;
    assert_eq!(kind("a"), RustBindingKind::Param);
    assert_eq!(kind("b"), RustBindingKind::Let);
    assert_eq!(kind("c"), RustBindingKind::For);
    assert_eq!(kind("d"), RustBindingKind::Arm);
    assert_eq!(kind("e"), RustBindingKind::Cond);
}
