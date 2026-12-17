// codechi:test zit
use std::collections::HashMap;

use super::bind_pattern::bind_pattern;
use super::read_rust_scopes::read_rust_scopes;
use super::rust_binding_kind::RustBindingKind;

#[test]
fn a_tuple_alone_binds_its_names_by_place_and_keeps_the_scrutinee() {
    let code = "(k, mut v)";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_pattern(&s, (0, code.len()), RustBindingKind::For, (20, 30), Some("map"), &mut out);
    let v = &out["v"][0];
    assert_eq!((v.at, v.from, v.to), (8, 20, 30));
    assert_eq!(v.site.as_ref().map(|s| (s.path.as_str(), s.index)), Some(("", Some(1))));
    assert_eq!(v.scrutinee.as_deref(), Some("map"));
    assert_eq!(out["k"][0].site.as_ref().and_then(|s| s.index), Some(0));
}

#[test]
fn any_other_pattern_is_walked() {
    let code = "Some(x)";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_pattern(&s, (0, code.len()), RustBindingKind::Cond, (0, 9), None, &mut out);
    assert_eq!(out["x"][0].site.as_ref().map(|s| s.path.as_str()), Some("Some"));
}
