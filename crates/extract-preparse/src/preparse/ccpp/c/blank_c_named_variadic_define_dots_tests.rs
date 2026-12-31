// codechi:test zut
use super::blank_c_named_variadic_define_dots;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_named_variadic_define_dots(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_the_dots_of_a_named_variadic_parameter() {
    assert_eq!(run("#define verbose(env, fmt, args...) f(fmt, ##args)\n"), "#define verbose(env, fmt, args   ) f(fmt, ##args)\n");
    assert_eq!(run("  # define V(a...) \\\n  x"), "  # define V(a   ) \\\n  x");
}

#[test]
fn leaves_standard_variadics_and_other_lines() {
    for src in ["#define V(fmt, ...) f(fmt)\n", "void f(int a, ...);\n", "#define V x...\n"] {
        assert_eq!(run(src), src);
    }
}
