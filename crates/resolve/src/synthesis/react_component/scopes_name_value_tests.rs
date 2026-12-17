// codechi:test zit
use super::loaded::Loaded;
use super::scopes::Scopes;

// `nameValue`, 4fdda779 frameworks/react.ts:1870-1873: what the scope binds, null included, else a name of the file.

#[test]
fn unbound_name_is_a_name_of_the_file() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    assert_eq!(scopes.name_value("Page", root), Some(Loaded::Name { name: "Page".into() }));
}

#[test]
fn name_bound_to_nothing_holds_nothing() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "Page", None);
    assert_eq!(scopes.name_value("Page", root), None);
}

#[test]
fn bound_name_holds_its_value() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", Some(Loaded::Module { spec: "./a".into() }));
    assert_eq!(scopes.name_value("m", root), Some(Loaded::Module { spec: "./a".into() }));
}
