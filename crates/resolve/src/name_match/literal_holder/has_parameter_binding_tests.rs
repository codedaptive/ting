// codechi:test zut
//! `has_parameter_binding`: a bare arrow parameter or a balanced parameter list that opens a body (fork
//! name-matcher.ts:31721-31735).

use super::has_parameter_binding::has_parameter_binding;

#[test]
fn zut_has_parameter_binding_reads_parameter_lists() {
    for (code, expected) in [
        ("x => x + 1", true),
        ("function (a, x) {", true),
        ("if (x) {", false),
        ("(xy) =>", false),
        ("(x): T => ", true),
    ] {
        assert_eq!(has_parameter_binding(code, "x"), expected, "{code}");
    }
}
