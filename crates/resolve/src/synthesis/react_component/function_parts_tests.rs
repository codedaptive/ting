// codechi:test zit
use super::function_parts::function_parts;
use super::function_parts_type::FunctionParts;

// 4fdda779 frameworks/react.ts:1645-1694.

fn parts<'a>(params: &'a str, body: &'a str, block: bool) -> Option<FunctionParts<'a>> {
    Some(FunctionParts {
        params,
        body,
        block,
    })
}

#[test]
fn arrow_with_an_expression_body() {
    assert_eq!(function_parts(" (a, b) => a "), parts("a, b", "a", false));
}

#[test]
fn async_arrow_with_one_bare_parameter_and_a_block() {
    assert_eq!(function_parts("async x => { return x; }"), parts("x", " return x; ", true));
}

#[test]
fn function_expression() {
    assert_eq!(function_parts("function named(a) { return a; }"), parts("a", " return a; ", true));
}

#[test]
fn return_type_is_skipped() {
    assert_eq!(function_parts("async (): Promise<X> => import('./a')"), parts("", "import('./a')", false));
}

#[test]
fn call_is_no_function() {
    assert_eq!(function_parts("foo(1)"), None);
}

#[test]
fn block_with_more_after_it_is_no_function() {
    assert_eq!(function_parts("function () {} extra"), None);
    assert_eq!(function_parts("() => { a } b"), None);
}
