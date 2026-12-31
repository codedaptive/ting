// codechi:test zut
use super::blank_c_trailing_param_attr_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_trailing_param_attr_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_a_macro_after_a_parameter_name() {
    let src = "int f(int argc UNUSED, struct r *repo UNUSED)";
    assert_eq!(run(src), src.replace("UNUSED", "      "));
    for src in ["f(a, FOO)", "int x = A + FOO;", "f(argc UNUSEDx)", "f(argc AB)"] {
        assert_eq!(run(src), src);
    }
}
