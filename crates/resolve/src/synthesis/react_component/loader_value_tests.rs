// codechi:test zit
use super::loaded::Loaded;
use super::loader_value::loader_value;
use super::scopes::Scopes;

// 4fdda779 frameworks/react.ts:1632-1643, with `parameterPattern` :1696-1704.

fn module(spec: &str) -> Loaded {
    Loaded::Module { spec: spec.into() }
}

fn export(spec: &str, name: &str) -> Loaded {
    Loaded::Export {
        spec: spec.into(),
        name: name.into(),
    }
}

fn call(text: &str, param: Option<Loaded>) -> Option<Loaded> {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    loader_value(text, root, param, &mut scopes)
}

#[test]
fn expression_body() {
    assert_eq!(call("() => import('./a')", None), Some(module("./a")));
}

#[test]
fn first_parameter_takes_the_argument() {
    assert_eq!(call("(m) => m.Chart", Some(module("./c"))), Some(export("./c", "Chart")));
}

#[test]
fn typed_destructured_parameter() {
    assert_eq!(call("({ default: Page }: Module) => Page", Some(module("./c"))), Some(export("./c", "default")));
}

#[test]
fn rest_parameter_takes_the_argument_whole() {
    assert_eq!(call("(...rest) => rest", Some(module("./c"))), Some(module("./c")));
}

#[test]
fn second_parameter_holds_nothing() {
    assert_eq!(call("(a, b) => b", Some(module("./c"))), None);
}

#[test]
fn block_body_returns() {
    let text = "async () => { const m = await import('./a'); return m.Page; }";
    assert_eq!(call(text, None), Some(export("./a", "Page")));
}

#[test]
fn no_function_is_nothing() {
    assert_eq!(call("notAFunction", None), None);
}
