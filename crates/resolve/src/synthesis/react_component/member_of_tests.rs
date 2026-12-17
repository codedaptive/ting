// codechi:test zit
use super::loaded::Loaded;
use super::member_of::member_of;
use super::scopes::Scopes;

// 4fdda779 frameworks/react.ts:1875-1881.

#[test]
fn member_of_a_module_is_its_export() {
    let mut scopes = Scopes::default();
    let value = Some(Loaded::Module { spec: "./a".into() });
    assert_eq!(
        member_of(value, "Page", &mut scopes),
        Some(Loaded::Export {
            spec: "./a".into(),
            name: "Page".into()
        })
    );
}

#[test]
fn member_of_an_object_is_read_in_its_scope() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", Some(Loaded::Module { spec: "./m".into() }));
    let object = Some(Loaded::Object {
        text: "Page: m, Other: 1".into(),
        scope: root,
    });
    assert_eq!(member_of(object, "Page", &mut scopes), Some(Loaded::Module { spec: "./m".into() }));
}

#[test]
fn missing_key_or_other_value_has_no_member() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    let object = Some(Loaded::Object {
        text: "a: 1".into(),
        scope: root,
    });
    assert_eq!(member_of(object, "b", &mut scopes), None);
    assert_eq!(member_of(Some(Loaded::Name { name: "x".into() }), "b", &mut scopes), None);
    assert_eq!(member_of(None, "b", &mut scopes), None);
}
