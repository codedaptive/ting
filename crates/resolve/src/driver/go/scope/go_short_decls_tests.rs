// codechi:test zit
use super::{go_short_decls, GoDecl, GoDeclKind, GoDeclValue};
use std::collections::HashMap;

fn decls(code: &str) -> HashMap<String, Vec<GoDecl>> {
    let mut decls = HashMap::new();
    go_short_decls(code, &mut decls);
    decls
}

#[test]
fn every_name_of_the_list_is_a_local() {
    // Fork name-matcher.ts:3451-3465.
    let found = decls("a, b := f()");
    assert_eq!(found["a"][0].at, 0);
    assert_eq!(found["b"][0].at, 3);
    for name in ["a", "b"] {
        assert_eq!(found[name][0].kind, GoDeclKind::Local);
        assert_eq!(found[name][0].type_, None);
    }
}

#[test]
fn a_lone_name_takes_a_literal_or_new_type() {
    // Fork name-matcher.ts:3472-3476.
    let found = decls("x := &pkg.T{}");
    assert_eq!(found["x"][0].type_.as_deref(), Some("pkg.T"));
    assert_eq!(found["x"][0].from.as_deref(), Some("pkg"));
    assert_eq!(decls("x := new(T)")["x"][0].type_.as_deref(), Some("T"));
    assert_eq!(decls("s := struct{}{}")["s"][0].type_, None);
    assert_eq!(decls("a, b := T{}, T{}")["a"][0].type_, None);
}

#[test]
fn the_lead_decides_header_and_case() {
    // Fork name-matcher.ts:3466-3468.
    assert_eq!(decls(" if err := f(); err != nil {")["err"][0].kind, GoDeclKind::Header);
    assert_eq!(decls("} else if v := g(); v {")["v"][0].kind, GoDeclKind::Header);
    assert_eq!(decls("\tfor i := 0; i < n; i++ {")["i"][0].kind, GoDeclKind::Header);
    assert_eq!(decls(" case v := <-ch:")["v"][0].kind, GoDeclKind::Case);
    assert_eq!(decls("} else x := 1")["x"][0].kind, GoDeclKind::Local);
}

#[test]
fn a_list_stops_at_a_selector_or_a_numeral() {
    // Fork name-matcher.ts:3458.
    let found = decls("x.y, c := f()");
    assert!(found.contains_key("c"));
    assert!(!found.contains_key("y"));
    assert!(decls("1x := 2").is_empty());
}

#[test]
fn the_blank_identifier_declares_nothing() {
    let found = decls("_ , y := f()");
    assert!(!found.contains_key("_"));
    assert_eq!(found["y"][0].at, 4);
}

#[test]
fn value_place() {
    // Fork name-matcher.ts:3480.
    let rows = [
        ("s := newStore(x)", "s", (4, 0, 1)),
        ("in, out := &in.Items, &out.Items", "in", (10, 0, 2)),
        ("in, out := &in.Items, &out.Items", "out", (10, 1, 2)),
    ];
    for (code, name, (at, k, n)) in rows {
        assert_eq!(decls(code)[name][0].value, Some(GoDeclValue { at, k, n }), "{code:?} {name}");
    }
}

#[test]
fn callee() {
    // Fork name-matcher.ts:3476-3478: a call of the file's own package, never one a package qualifies or a builtin.
    let rows = [
        ("s := newStore(x)", "s", Some("newStore")),
        ("n := len(x)", "n", None),
        ("c := pkg.New()", "c", None),
    ];
    for (code, name, want) in rows {
        assert_eq!(decls(code)[name][0].callee.as_deref(), want, "{code:?}");
    }
}
