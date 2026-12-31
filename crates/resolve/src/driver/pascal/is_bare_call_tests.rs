// codechi:test rit
use super::is_bare_call;
use super::pascal_fixture::{pref, project};
use ::resolve_base::types::UnresolvedRef;

#[test]
fn zut_is_bare_call() {
    let ctx = project(&[("u.pas", "  Reset(F); GetKey(P).Reset;\n\u{e9} Reset;\n")], vec![]);
    let rows = [
        ("Reset", 1, 2, true),
        ("reset", 1, 2, true),
        ("Reset", 1, 22, true),
        ("Reset", 1, 12, false),
        ("Reset", 1, 3, false),
        ("GetKey.Reset", 1, 12, false),
        ("", 1, 2, false),
        ("Reset", 2, 2, true),
        ("Reset", 9, 0, false),
    ];
    for (name, line, column, expected) in rows {
        let r = UnresolvedRef { reference_name: name.into(), column, ..pref("caller", "u.pas", line) };
        assert_eq!(is_bare_call(&r, &ctx), expected, "{name} at {line}:{column}");
    }
}
