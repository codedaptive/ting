// codechi:test zit
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_at::rust_binding_at;
use super::rust_binding_kind::RustBindingKind;

#[test]
fn the_innermost_latest_binding_wins() {
    let code = "fn f(x: u8) { let x = 2; { let x = 3; x; } x; }";
    let s = read_rust_scopes(code);
    let inner = code.find("x; }").unwrap_or(0);
    let (b, ambiguous) = rust_binding_at(&s, "x", inner).expect("bound");
    assert_eq!((b.kind, b.init.as_deref(), ambiguous), (RustBindingKind::Let, Some("3"), false));
    let outer = code.rfind("x;").unwrap_or(0);
    assert_eq!(rust_binding_at(&s, "x", outer).and_then(|(b, _)| b.init.clone()).as_deref(), Some("2"));
    assert!(rust_binding_at(&s, "y", inner).is_none());
}

#[test]
fn a_name_two_alternatives_bind_is_ambiguous() {
    let code = "fn f() { match v { A(x) | B(x) => x, } }";
    let s = read_rust_scopes(code);
    let at = code.find("=> x").unwrap_or(0) + 3;
    assert_eq!(rust_binding_at(&s, "x", at).map(|(_, a)| a), Some(true));
}
