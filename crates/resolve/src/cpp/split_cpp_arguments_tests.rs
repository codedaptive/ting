// codechi:test zut
//! `split_cpp_arguments`: top-level commas split; brackets, literals and template argument lists hold theirs.

use super::split_cpp_arguments::split_cpp_arguments;

#[test]
fn zut_split_cpp_arguments() {
    let mut failures = Vec::new();
    for (row, text, want) in [
        ("brackets and templates hold their commas", "a, f(b, c), d<e, f>", vec!["a", "f(b, c)", "d<e, f>"]),
        ("a literal holds its comma", r#""x, y", 'a'"#, vec![r#""x, y""#, "'a'"]),
        ("an escaped quote stays in its literal", r#""a\", b", c"#, vec![r#""a\", b""#, "c"]),
        ("a spaced < compares", "a < b, c > d", vec!["a < b", "c > d"]),
        ("a < whose list a brace closes compares", r#"{"d", x<0 ? a : b}, y"#, vec![r#"{"d", x<0 ? a : b}"#, "y"]),
        ("<< shifts", "x<<1, y", vec!["x<<1", "y"]),
        ("-> is no closing >", "std::map<int, f->g> m, 2", vec!["std::map<int, f->g> m", "2"]),
        ("pieces trimmed, empty last dropped", "  argc ,  argv  ", vec!["argc", "argv"]),
        ("nothing", "   ", vec![]),
    ] {
        let got = split_cpp_arguments(text);
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
