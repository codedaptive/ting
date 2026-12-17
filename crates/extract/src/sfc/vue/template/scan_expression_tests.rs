// codechi:test zit
use super::{scan_expression, VueTemplateCall};

fn calls(expr: &str, local: &dyn Fn(&str) -> bool) -> Vec<(String, usize)> {
    let mut out: Vec<VueTemplateCall> = Vec::new();
    scan_expression(expr.as_bytes(), 0, expr.len(), local, &mut out);
    out.into_iter().map(|c| (c.name, c.offset)).collect()
}

fn names(expr: &str) -> Vec<String> {
    calls(expr, &|_| false).into_iter().map(|(n, _)| n).collect()
}

const NONE: [&str; 0] = [];

#[test]
fn a_call_at_its_callee_offset() {
    assert_eq!(calls("  a.b(c(1))", &|_| false), [("a.b".to_string(), 2), ("c".to_string(), 6)]);
}

#[test]
fn outer_and_parameter_names_are_local() {
    assert_eq!(names("item.go()"), ["item.go"]);
    assert!(calls("item.go()", &|n| n == "item").is_empty());
    assert_eq!(names("(a, { b }) => a() + b() + c()"), ["c"]);
    assert_eq!(names("x => x()"), NONE);
    assert_eq!(names("function (p) { return p() }"), NONE);
}

#[test]
fn template_literal_substitutions_are_appended_first() {
    assert_eq!(names("f(`${g()}`)"), ["g", "f"]);
}

#[test]
fn numbers_division_regexes_and_optional_calls() {
    assert_eq!(names("1.5e3 / f(2) / g(3)"), ["f", "g"]);
    assert_eq!(names("/a(b)/.test(s) && h()"), ["h"]);
    assert_eq!(names("x?.[0] ?? y?.(1)"), ["y"]);
}

#[test]
fn new_dollar_helpers_and_globals_are_not_calls_and_a_method_shorthand_is_dropped() {
    assert_eq!(names("new Foo(bar) && $emit('x') && Math.max(1)"), NONE);
    assert_eq!(names("new Foo(bar())"), ["bar"]);
    assert_eq!(names("{ fmt(v) { return v } }"), NONE);
}
