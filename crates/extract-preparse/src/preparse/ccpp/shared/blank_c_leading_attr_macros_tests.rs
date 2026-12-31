// codechi:test zut
use super::blank_c_leading_attr_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_leading_attr_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_a_macro_before_a_return_type_and_a_name() {
    let sp = |n: usize| " ".repeat(n);
    assert_eq!(run("SEC_ATTR UINT32 masked_entry(VOID) { return 0; }"), format!("{}UINT32 masked_entry(VOID) {{ return 0; }}", sp(9)));
    assert_eq!(run("  INIT_TEXT char *\n  name (void);"), format!("{}char *\n  name (void);", sp(12)));
}

#[test]
fn leaves_calls_definitions_and_builtin_returns() {
    for src in ["UINT32 f(void);", "MACRO name(x);", "#define FOO int f(", "MACRO unsigned int f(void);", "ABx int f();", "AB int f();"] {
        assert_eq!(run(src), src);
    }
}
