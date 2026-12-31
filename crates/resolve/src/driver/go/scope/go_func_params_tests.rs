// codechi:test zit
use super::{go_func_params, GoDecl, GoDeclKind};
use std::collections::HashMap;

fn decls(code: &str) -> HashMap<String, Vec<GoDecl>> {
    let mut decls = HashMap::new();
    go_func_params(code, &mut decls);
    decls
}

#[test]
fn a_parameter_is_bound_in_the_body() {
    // Fork name-matcher.ts:3518-3526.
    let found = decls("func f(a int) {\n}\n");
    let a = &found["a"][0];
    assert_eq!((a.at, a.kind, a.body, a.type_.as_deref()), (7, GoDeclKind::Param, Some(14), Some("int")));
}

#[test]
fn a_func_after_a_type_marker_is_a_type() {
    // Fork name-matcher.ts:3519.
    assert!(decls("var fs []func(x int)\n").is_empty());
    assert!(decls("x chan func(y int) {\n}\n").is_empty());
    assert!(!decls("func f() func(z int) {\n}\n").contains_key("z"));
}

#[test]
fn a_function_type_declares_nothing() {
    assert!(decls("type H func(w W)\n").is_empty());
}
