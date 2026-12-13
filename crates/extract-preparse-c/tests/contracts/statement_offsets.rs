use extract_preparse_c::pre_parse_c;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&pre_parse_c(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn keeps_every_line_and_column_and_a_crlf_line_end() {
    // EACH introduces a block. The earlier annotation pass blanks ASSERT before g.
    let src = "void f(void) {\r\n    EACH(1) {\r\n    }\r\n    ASSERT(2)\r\n    g();\r\n}\r\n";
    assert_eq!(
        run(src),
        "void f(void) {\r\n    EACH;   {\r\n    }\r\n             \r\n    g();\r\n}\r\n"
    );
}

#[test]
fn a_conditional_branch_that_leaves_a_brace_open_does_not_lose_the_rest_of_the_file() {
    // The fork's c-statement-macro-names test: g's call keeps its name despite the unmatched branch brace.
    let src = [
        "void f(int a) {",
        "#ifdef X",
        "    if (a) {",
        "#else",
        "    if (!a) {",
        "#endif",
        "        a--;",
        "    }",
        "}",
        "void g(int a) {",
        "    EACH(a) {",
        "        a--;",
        "    }",
        "}",
        "",
    ]
    .join("\n");
    let out = run(&src);
    assert!(out.contains("    EACH;   {"), "{out}");
}

#[test]
fn a_surrogate_pair_before_or_inside_the_call_keeps_every_utf16_offset() {
    // One space per UTF-16 unit: each emoji is two units, so its blank is two spaces.
    let src = [
        "void f(void) {",
        "    g(\"😀\");",
        "    EACH(a, \"😀\") {",
        "        a--;",
        "    }",
        "    EACH(b,",
        "         \"😀\") {",
        "        b--;",
        "    }",
        "}",
        "static const int t[] = {",
        "    entry(\"😀\")",
        "    last",
        "};",
        "",
    ]
    .join("\n");
    let expected = [
        "void f(void) {",
        "    g(\"😀\");",
        &format!("    EACH;{} {{", " ".repeat(8)),
        "        a--;",
        "    }",
        "    EACH;  ",
        &format!("{} {{", " ".repeat(14)),
        "        b--;",
        "    }",
        "}",
        "static const int t[] = {",
        &" ".repeat(15),
        "    last",
        "};",
        "",
    ]
    .join("\n");
    let out = run(&src);
    assert_eq!(out, expected);
    assert_eq!(out.encode_utf16().count(), src.encode_utf16().count());
    let at = |s: &str, marker: &str| s[..s.find(marker).unwrap()].encode_utf16().count();
    for marker in ["a--;", "b--;", "last"] {
        assert_eq!(at(&out, marker), at(&src, marker), "{marker}");
    }
}
