// codechi:test zut
use super::js_has_parameter::js_has_parameter;

/// Fork name-matcher.ts:13747-13752,14118-14129,14153-14161: `x` is a parameter when the `(` of the list it sits in
/// opens a function's parameters; not in a call's arguments, an object, after a `;`, or 2000 characters past the `(`.
#[test]
fn zut_js_has_parameter_finds_the_list() {
    let rows: Vec<(String, bool)> = vec![
        ("function f(a, x) {}".into(), true),
        ("const g = (a = [1, 2], x) => a;".into(), true),
        ("f(a, x);".into(), false),
        ("const o = { a, x };".into(), false),
        ("(a; x) => 1".into(), false),
        (format!("({}x) => 1", " ".repeat(1999)), true),
        (format!("({}x) => 1", " ".repeat(2000)), false),
    ];
    for (source, expected) in rows {
        assert_eq!(js_has_parameter(&source, "x"), expected, "{source}");
    }
}
