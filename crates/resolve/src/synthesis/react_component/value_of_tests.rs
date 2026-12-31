// codechi:test zit
use super::loaded::Loaded;
use super::scopes::Scopes;
use super::value_of::value_of;

// 4fdda779 frameworks/react.ts:1809-1868.

fn module(spec: &str) -> Loaded {
    Loaded::Module { spec: spec.into() }
}

fn export(spec: &str, name: &str) -> Loaded {
    Loaded::Export {
        spec: spec.into(),
        name: name.into(),
    }
}

fn eval(text: &str) -> Option<Loaded> {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    scopes.bind(root, "m", Some(module("./m")));
    value_of(text, root, &mut scopes)
}

#[test]
fn dynamic_import_is_its_module() {
    assert_eq!(eval("import('./a')"), Some(module("./a")));
    assert_eq!(eval("await import(\"./a\")"), Some(module("./a")));
}

#[test]
fn template_spec_is_not_read() {
    assert_eq!(eval("import(`./a`)"), None);
}

#[test]
fn members_of_a_parenthesized_await() {
    assert_eq!(eval("(await import('./a')).default"), Some(export("./a", "default")));
}

#[test]
fn then_callback_picks_an_export() {
    assert_eq!(eval("import('./a').then((x) => x.Page)"), Some(export("./a", "Page")));
}

#[test]
fn bound_name_with_dot_optional_and_bracket_members() {
    assert_eq!(eval("m.Page"), Some(export("./m", "Page")));
    assert_eq!(eval("m?.Page"), Some(export("./m", "Page")));
    assert_eq!(eval("m['Page']"), Some(export("./m", "Page")));
}

#[test]
fn promise_all_is_an_array_of_values() {
    let items = vec![Some(module("./a")), Some(Loaded::Name { name: "x".into() })];
    assert_eq!(eval("Promise.all([import('./a'), x])"), Some(Loaded::Array { items }));
}

#[test]
fn object_literal_keeps_its_text_and_scope() {
    assert_eq!(eval("{ default: x }"), Some(Loaded::Object { text: " default: x ".into(), scope: 0 }));
}

#[test]
fn call_of_a_name_is_not_read() {
    assert_eq!(eval("foo()"), None);
}

#[test]
fn then_on_anything_but_a_module_is_not_read() {
    assert_eq!(eval("x.then((y) => y)"), None);
}
