// codechi:test zit
use super::loaded::Loaded;
use super::loaded_page::loaded_page;
use super::loaded_page_type::LoadedPage;
use super::scopes::Scopes;

// 4fdda779 frameworks/react.ts:819-830.

fn page(spec: &str, member: &str) -> Option<LoadedPage> {
    Some(LoadedPage {
        spec: spec.into(),
        member: member.into(),
    })
}

#[test]
fn module_is_its_default_export() {
    let mut scopes = Scopes::default();
    assert_eq!(loaded_page(Some(Loaded::Module { spec: "./a".into() }), &mut scopes), page("./a", "default"));
}

#[test]
fn export_is_that_export() {
    let mut scopes = Scopes::default();
    let value = Loaded::Export {
        spec: "./a".into(),
        name: "Chart".into(),
    };
    assert_eq!(loaded_page(Some(value), &mut scopes), page("./a", "Chart"));
}

#[test]
fn object_default_is_read_in_its_scope() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", Some(Loaded::Module { spec: "./c".into() }));
    let value = Loaded::Object {
        text: " default: m.Chart ".into(),
        scope: root,
    };
    assert_eq!(loaded_page(Some(value), &mut scopes), page("./c", "Chart"));
}

#[test]
fn anything_else_is_no_page() {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    assert_eq!(loaded_page(Some(Loaded::Name { name: "x".into() }), &mut scopes), None);
    let no_default = Loaded::Object {
        text: "Chart: 1".into(),
        scope: root,
    };
    assert_eq!(loaded_page(Some(no_default), &mut scopes), None);
    assert_eq!(loaded_page(None, &mut scopes), None);
}
