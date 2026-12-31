// codechi:test zut
use super::closes_parameter_list;

fn check(code: &str) -> bool {
    closes_parameter_list(code.as_bytes(), code.rfind(')').unwrap())
}

#[test]
fn a_function_or_operator_parameter_list_closes() {
    assert!(check("void Wait()"));
    assert!(check("~Any()"));
    assert!(check("bool operator==(const A& o)"));
    assert!(check("R operator()(int x)"));
    assert!(check("operator bool()"));
    assert!(check("int f(g(1), 2)"));
}

#[test]
fn keywords_casts_macros_and_statements_do_not() {
    assert!(!check("if (x)"));
    assert!(!check("y = (int)"));
    assert!(!check("FMT_PRAGMA(x)"));
    assert!(!check("X(x)"));
    assert!(!check("sizeof(T)"));
    assert!(!check("{ x)"));
}
