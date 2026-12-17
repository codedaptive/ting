// codechi:test zit
use super::loaded::Loaded;
use super::scopes::Scopes;

// `scope.set(name, value)`, 4fdda779 frameworks/react.ts:1893: a later binding replaces an earlier one.

#[test]
fn later_binding_replaces_the_earlier() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", Some(Loaded::Module { spec: "./a".into() }));
    scopes.bind(root, "m", None);
    assert_eq!(scopes.0[root].get("m"), Some(&None));
}

#[test]
fn binds_in_the_named_scope_only() {
    let mut scopes = Scopes::default();
    let first = scopes.open(None);
    let second = scopes.open(None);
    scopes.bind(second, "m", None);
    assert_eq!(scopes.0[first].get("m"), None);
    assert_eq!(scopes.0[second].get("m"), Some(&None));
}
