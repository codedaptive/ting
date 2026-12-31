// codechi:test zut
use super::blank_c_designated_macro_args;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_designated_macro_args(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn empties_a_statement_macro_with_designators() {
    let args = "pidProfile_t, pidProfile,\n    .pid = { [PID_ROLL] = 1 },\n";
    let src = format!("void f(void) {{\n    RESET_CONFIG({args});\n}}\n");
    let blank: String = args.chars().map(|c| if c == '\n' { c } else { ' ' }).collect();
    assert_eq!(run(&src), format!("void f(void) {{\n    RESET_CONFIG({blank});\n}}\n"));
}

#[test]
fn leaves_comparisons_non_statements_and_raw_designators() {
    for src in ["  CHECK(a == b);\n", "  M(.x = 1) + 2;\n", "  call(.x = 1);\n", "  M(.x == 1);\n"] {
        assert_eq!(run(src), src);
    }
    // The fork's raw-string test: a designator inside a raw argument does not count.
    let literal = "R\"TAG(\" ) .fake = 1 ( \")TAG\"";
    let head = "void reset(void) {\n  RESET_THING(";
    let tail = ");\n}\n";
    assert_eq!(run(&format!("{head}{literal}{tail}")), format!("{head}{literal}{tail}"));
    let args = format!("{literal}, .field = 1");
    assert_eq!(run(&format!("{head}{args}{tail}")), format!("{head}{}{tail}", " ".repeat(args.len())));
}
