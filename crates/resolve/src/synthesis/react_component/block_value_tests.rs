// codechi:test zit
use super::block_value::block_value;
use super::loaded::Loaded;
use super::scopes::Scopes;

// 4fdda779 frameworks/react.ts:1706-1761.

fn module(spec: &str) -> Loaded {
    Loaded::Module { spec: spec.into() }
}

fn run(body: &str) -> Option<Loaded> {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    block_value(body, root, &mut scopes)
}

#[test]
fn first_top_level_return() {
    assert_eq!(run(" return import('./a'); "), Some(module("./a")));
}

#[test]
fn declarations_are_bound_on_the_way() {
    assert_eq!(run("const m = import('./a'), n = 1; return m;"), Some(module("./a")));
}

#[test]
fn nested_block_return_is_its_own() {
    assert_eq!(run("if (x) { return import('./b'); } return import('./a');"), Some(module("./a")));
}

#[test]
fn member_named_return_is_no_statement() {
    assert_eq!(run("a.return(import('./b')); return import('./a');"), Some(module("./a")));
}

#[test]
fn declared_function_name_holds_nothing() {
    assert_eq!(run("function Page() {} return Page;"), None);
}

#[test]
fn no_return_or_unclosed_bracket_is_nothing() {
    assert_eq!(run("const a = 1;"), None);
    assert_eq!(run("f( return import('./a');"), None);
}
