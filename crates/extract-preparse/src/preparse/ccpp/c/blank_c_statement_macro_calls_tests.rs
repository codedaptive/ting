// codechi:test zit
use super::blank_c_statement_macro_calls;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_statement_macro_calls(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn blanks_an_iterator_macro_before_its_block() {
    let head = "list_for_each_entry(pos, head, member)";
    assert_eq!(run(&format!("  {head} {{\n    x();\n  }}\n")), format!("  {} {{\n    x();\n  }}\n", blank(head)));
    assert_eq!(run("\tPG_FOREACH(reg)\n\t{\n"), "\t               \n\t{\n");
    // Wrapped arguments.
    let src = "\thlist_for_each_entry_rcu(p, head, hlist,\n\t\tlockdep_is_held(&m)) {\n";
    assert_eq!(run(src), format!("\t{}\n{} {{\n", blank("hlist_for_each_entry_rcu(p, head, hlist,"), blank("\t\tlockdep_is_held(&m))")));
}

#[test]
fn leaves_calls_keywords_constructors_and_file_scope() {
    for src in ["  foo(x);\n", "  if (x) {\n", "  Widget(int a) {\n", "foo(x) {\n", "  foo(x)\n  + 1;\n", "  foo(a,\n  b);\n"] {
        assert_eq!(run(src), src);
    }
}

#[test]
fn a_raw_string_argument_neither_unbalances_nor_hides_the_call() {
    // The fork's raw-string test: the call starts a statement of the body, so its name stays as `name;`.
    let annotation = "for_each_item(R\"TAG(\" ) unbalanced ( \" \\\nUE_DEPRECATED(\n)TAG\")";
    let head = "void iterate() {\n  ";
    let tail = " {\n    visit();\n  }\n}\n";
    let kept = "for_each_item;";
    assert_eq!(
        run(&format!("{head}{annotation}{tail}")),
        format!("{head}{kept}{}{tail}", blank(&annotation[kept.len()..]))
    );
}

fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

#[test]
fn a_run_of_statement_macros_each_keeps_its_name() {
    // The fork's c-statement-macro-names test: a run of them, each without its `;`.
    let src = [
        "#define check_len(c) ((void)0)",
        "int h(int len) {",
        "    check_len(len != 0)",
        "    check_len(len != 1)",
        "    {",
        "        return len;",
        "    }",
        "}",
        "",
    ]
    .join("\n");
    assert_eq!(count(&run(&src), "check_len;"), 2);
}

#[test]
fn keeps_the_name_over_lines_after_a_label_and_in_a_nested_block() {
    // The fork's c-statement-macro-names test; three keep their name, the `else` and `do` bodies go whole.
    let src = [
        "#define EACH(a, b) for (;;)",
        "void f(int x, void *head) {",
        "    EACH(x,",
        "         head) {",
        "        x--;",
        "    }",
        "}",
        "void g(int x) {",
        "    if (x) {",
        "        EACH(x, 0) {",
        "            x--;",
        "        }",
        "    } else",
        "        EACH(x, 1) {",
        "            x++;",
        "        }",
        "    do",
        "        EACH(x, 2) {",
        "            x++;",
        "        }",
        "    while (x);",
        "out:",
        "    EACH(x, 3) {",
        "        x++;",
        "    }",
        "}",
        "",
    ]
    .join("\n");
    let out = run(&src);
    assert_eq!(out.encode_utf16().count(), src.encode_utf16().count());
    assert_eq!(count(&out, "EACH;"), 3, "{out}");
}

#[test]
fn keeps_the_name_in_the_block_of_an_else_a_do_a_case_and_a_statement_expression() {
    // The fork's c-statement-macro-names test.
    let src = [
        "#define EACH(a) for (;;)",
        "int g(int x) {",
        "    if (x) {",
        "        x--;",
        "    } else {",
        "        EACH(x) {",
        "            x--;",
        "        }",
        "    }",
        "    do {",
        "        EACH(x) {",
        "            x--;",
        "        }",
        "    } while (x);",
        "    switch (x) {",
        "    case 1:",
        "        EACH(x) {",
        "            x--;",
        "        }",
        "        break;",
        "    }",
        "    return ({",
        "        EACH(x) {",
        "            x--;",
        "        }",
        "        x;",
        "    });",
        "}",
        "",
    ]
    .join("\n");
    assert_eq!(count(&run(&src), "EACH;"), 4);
}

#[test]
fn goes_whole_as_the_body_of_a_control_statement() {
    // The fork's c-statement-macro-names test: the `else` or `while` comes after the body, so no `;` may stand there.
    let src = [
        "void g(int x) {",
        "    if (x)",
        "        EACH(x, 0) {",
        "            x--;",
        "        }",
        "    else",
        "        EACH(x, 1) {",
        "            x++;",
        "        }",
        "    do",
        "        EACH(x, 2) {",
        "            x++;",
        "        }",
        "    while (x);",
        "}",
        "",
    ]
    .join("\n");
    assert!(!run(&src).contains("EACH"));
}

#[test]
fn goes_whole_where_no_statement_can_stand() {
    // The fork's c-statement-macro-names test, through the whole C pipeline.
    let kept = regex::Regex::new(r"\b(?:entry|members|values|inner|tail);").unwrap();
    let sources: [&[&str]; 6] = [
        // In an initializer.
        &[
            "static const int table[] = {",
            "    entry(a)",
            "    entry(b)",
            "    last",
            "};",
            "",
        ],
        // In a struct's or an enum's body.
        &["struct s {", "    members(a)", "    int x;", "};", ""],
        &["enum e {", "    values(a)", "    last", "};", ""],
        // In a function, in an initializer again.
        &[
            "void f(void) {",
            "    int t[] = {",
            "        entry(a)",
            "        entry(b)",
            "        last",
            "    };",
            "    (void)t;",
            "}",
            "",
        ],
        // In the arguments of another macro.
        &[
            "void f(void) {",
            "    OUTER(",
            "        inner(a)",
            "        inner(b)",
            "        last",
            "    );",
            "}",
            "",
        ],
        // In an expression over lines.
        &[
            "int f(int a, int b) {",
            "    return a +",
            "        tail(a)",
            "        b;",
            "}",
            "",
        ],
    ];
    for lines in sources {
        let src = lines.join("\n");
        let out = String::from_utf16_lossy(&super::pre_parse_c(
            &src.encode_utf16().collect::<Vec<u16>>(),
        ));
        assert!(!kept.is_match(&out), "{out}");
    }
}

#[test]
fn keeps_every_line_and_column_and_a_crlf_line_end() {
    // The fork's c-statement-macro-names test.
    let src = "void f(void) {\r\n    EACH(1) {\r\n    }\r\n    ASSERT(2)\r\n    g();\r\n}\r\n";
    assert_eq!(
        run(src),
        "void f(void) {\r\n    EACH;   {\r\n    }\r\n    ASSERT;  \r\n    g();\r\n}\r\n"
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
