// codechi:test zit
use super::go_value_is_call;
use crate::driver::go::scope::{blank_go_code, read_go_scopes};

#[test]
fn a_call_or_conversion_value_is_a_call() {
    // Fork name-matcher.ts:26988-27006, values from 3480 and 3491-3498.
    let rows = [
        ("a, b := f(), g()\n", "b", true),
        ("a, b := f()\n", "a", true),
        ("x := pkg.F(1)\n", "x", true),
        ("x := a.b().C(y)\n", "x", true),
        ("x := T(y)\n", "x", true),
        ("if err := f(); err != nil {\n", "err", true),
        ("var a, b = f(), 2\n", "a", true),
        ("var a, b = f(), 2\n", "b", false),
        ("x := make([]int, 3)\n", "x", false),
        ("x := new(T)\n", "x", false),
        ("x := append(a, b)\n", "x", false),
        ("x := &T{}\n", "x", false),
        ("x := 1\n", "x", false),
        ("v := x.(T)\n", "v", false),
        ("switch v := x.(type) {\n", "v", false),
        ("for i, v := range xs {\n", "v", false),
        ("func f(p int) {}\n", "p", false),
    ];
    for (src, name, want) in rows {
        let index = read_go_scopes(&blank_go_code(src));
        assert_eq!(go_value_is_call(&index.decls[name][0], &index.code), want, "{src:?} {name}");
    }
}
