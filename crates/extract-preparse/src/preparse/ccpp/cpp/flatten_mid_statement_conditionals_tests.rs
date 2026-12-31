// codechi:test zut
use super::flatten_mid_statement_conditionals;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&flatten_mid_statement_conditionals(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn flattens_a_conditional_inside_an_initializer_list() {
    // nlohmann/json's shape.
    let lines = ["lexer() noexcept", "#ifdef JSON_NO_THREAD_LOCAL", "  : m_okay(false)", "#else", "  : m_okay(true)", "#endif", "{}"];
    let want = [lines[0].to_string(), blank(lines[1]), lines[2].to_string(), blank(lines[3]), blank(lines[4]), blank(lines[5]), lines[6].to_string()];
    assert_eq!(run(&lines.join("\n")), want.join("\n"));
}

#[test]
fn leaves_conditionals_between_declarations() {
    for src in [
        "int a;\n#ifdef X\nint b;\n#else\nint c;\n#endif\n",
        "class A {\npublic:\n#if X\nint b;\n#endif\n};\n",
        "RAPIDJSON_DIAG_OFF(padded)\n#if X\nint b;\n#endif\n",
        "/* note */\n#if X\nint b;\n#endif\n",
        "label:\n#if X\nint b;\n#endif\n",
    ] {
        assert_eq!(run(src), src);
    }
}

#[test]
fn a_hash_in_a_block_comment_is_no_directive_and_crlf_is_kept() {
    let src = "x = f(a,\n/* start\n#if X\n*/\n  b);\n";
    assert_eq!(run(src), src);
    let crlf = "template <class T>\r\n#if defined(X)\r\nconstexpr\r\n#endif\r\nauto get();\r\n";
    let want = format!("template <class T>\r\n{}\r\nconstexpr\r\n{}\r\nauto get();\r\n", blank("#if defined(X)"), blank("#endif"));
    assert_eq!(run(crlf), want);
}
