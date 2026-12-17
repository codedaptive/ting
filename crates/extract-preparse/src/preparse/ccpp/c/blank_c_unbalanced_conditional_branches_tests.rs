// codechi:test zut
use super::blank_c_unbalanced_conditional_branches;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_unbalanced_conditional_branches(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn whole_statement_groups_stay() {
    let src = "#ifdef X\nint a;\n#else\nint b;\n#endif\n";
    assert_eq!(run(src), src);
}

#[test]
fn a_balanced_damaged_group_keeps_every_branch_without_its_directives() {
    let src = "if (a) {\n}\n#ifdef X\nelse if (b) { x(); }\n#endif\n";
    let want = "if (a) {\n}\n        \nelse if (b) { x(); }\n      \n";
    assert_eq!(run(src), want);
}

#[test]
fn an_unbalanced_feature_test_keeps_its_else_branch() {
    let src = "#ifdef WIN32\nint umain(void) {\n#else\nint main(void) {\n#endif\n  return 0;\n}\n";
    let want = format!("{}\n{}\n{}\nint main(void) {{\n{}\n  return 0;\n}}\n", blank("#ifdef WIN32"), blank("int umain(void) {"), blank("#else"), blank("#endif"));
    assert_eq!(run(src), want);
}

#[test]
fn if_zero_keeps_its_live_branch_and_crlf_survives() {
    let src = "#if 0\r\nvoid f(void) {\r\n#else\r\nvoid g(void) {\r\n#endif\r\n}\r\n";
    let want = format!("{}\r\n{}\r\n{}\r\nvoid g(void) {{\r\n{}\r\n}}\r\n", blank("#if 0"), blank("void f(void) {"), blank("#else"), blank("#endif"));
    assert_eq!(run(src), want);
}

#[test]
fn braces_in_comments_do_not_count() {
    let src = "#ifdef X\n/* { */ int a;\n#endif\n";
    assert_eq!(run(src), src);
}
