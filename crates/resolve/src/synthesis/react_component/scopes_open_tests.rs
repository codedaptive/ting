// codechi:test zit
use super::loaded::Loaded;
use super::scopes::Scopes;

// `new Map(outer)`, 4fdda779 frameworks/react.ts:1640: a new scope starts with what the outer one holds, and what
// it binds stays its own.

fn module(spec: &str) -> Option<Loaded> {
    Some(Loaded::Module { spec: spec.into() })
}

#[test]
fn fresh_scope_is_empty() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    assert_eq!(root, 0);
    assert!(scopes.0[root].is_empty());
}

#[test]
fn inner_scope_copies_the_outer() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", module("./a"));
    let inner = scopes.open(Some(root));
    assert_eq!(inner, 1);
    assert_eq!(scopes.0[inner].get("m"), Some(&module("./a")));
}

#[test]
fn inner_binding_leaves_the_outer_alone() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    let inner = scopes.open(Some(root));
    scopes.bind(inner, "m", module("./a"));
    assert_eq!(scopes.0[root].get("m"), None);
}
