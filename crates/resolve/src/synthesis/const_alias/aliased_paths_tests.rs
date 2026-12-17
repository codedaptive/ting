// codechi:test zut
use super::aliased_paths::aliased_paths;

#[test]
fn zut_the_initializers_that_hand_a_function_on() {
    // 4fdda779 __tests__/const-alias-flow.test.ts:81-107, 'the initializers that hand a function on'
    let rows: [(&str, &[&str]); 23] = [
        ("a.b", &["a.b"]),
        ("(a.b)", &["a.b"]),
        ("a?.b", &["a.b"]),
        ("a.b.c", &["a.b.c"]),
        ("fn", &["fn"]),
        ("cond ? a.b : c.d", &["a.b", "c.d"]),
        ("(cond ? a.b : c.d)", &["a.b", "c.d"]),
        ("one.two ? a.b : c.d", &["a.b", "c.d"]),
        ("cond ? a.b : other ? c.d : e.f", &["a.b", "c.d", "e.f"]),
        ("get(x, \":\") ? a.b : c.d", &["a.b", "c.d"]),
        ("a.b ?? c.d", &["a.b", "c.d"]),
        ("a.b || c.d", &["a.b", "c.d"]),
        ("a.b ?? c.d ?? e.f", &["a.b", "c.d", "e.f"]),
        ("a.b || noop", &["a.b", "noop"]),
        ("a.b ?? (() => 1)", &["a.b"]),
        ("cond ? a.b : null", &["a.b"]),
        ("a.b as Handler", &["a.b"]),
        ("a.b satisfies Handler", &["a.b"]),
        ("a.b!", &["a.b"]),
        ("(cond ? a.b : c.d) as (p: string) => string", &["a.b", "c.d"]),
        ("(x as boolean) ? a.b : c.d", &["a.b", "c.d"]),
        ("cond /* why */ ? a.b : c.d", &["a.b", "c.d"]),
        ("cond\r\n  ? a.b\r\n  : c.d", &["a.b", "c.d"]),
    ];
    for (code, paths) in rows {
        assert_eq!(aliased_paths(code), paths, "{code:?}");
    }
}

#[test]
fn zut_an_initializer_that_hands_nothing_on() {
    // 4fdda779 __tests__/const-alias-flow.test.ts:109-115, '%s hands nothing on'
    let rows = [
        "1",
        "\"a.b\"",
        "`a.b`",
        "true",
        "null",
        "undefined",
        "this.x",
        "super.x",
        "a.b()",
        "a.b.bind(a)",
        "new a.B()",
        "[a.b]",
        "{ a: b.c }",
        "a.b + c.d",
        "a.b && c.d",
        "!a.b",
        "typeof a.b",
        "() => a.b",
        "a[b]",
        "useAuth as jest.Mock",
        "useAuth as unknown as jest.MockedFunction<typeof useAuth>",
        "api.load as Mock",
    ];
    for code in rows {
        assert_eq!(aliased_paths(code), Vec::<String>::new(), "{code:?}");
    }
}
