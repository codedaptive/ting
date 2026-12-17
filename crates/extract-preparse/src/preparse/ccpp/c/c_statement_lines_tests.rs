// codechi:test zit
use super::super::mask::mask_cpp_code;
use super::c_statement_lines;

fn target_lines(source: &str) -> Vec<bool> {
    let statements = c_statement_lines(&mask_cpp_code(&source.encode_utf16().collect::<Vec<_>>()));
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains("TARGET"))
        .map(|(i, _)| statements[i])
        .collect()
}

#[test]
fn a_function_body_and_nested_statement_blocks_hold_statements() {
    assert_eq!(
        target_lines("void f(void) {\n TARGET();\n {\n TARGET();\n }\n TARGET();\n}\n"),
        [true; 3]
    );
    assert_eq!(target_lines("void f(void)\n{\n TARGET();\n}\n"), [true]);
    assert_eq!(target_lines(" TARGET();\n"), [false]);
}

#[test]
fn a_control_heads_body_is_excluded_but_its_braced_contents_are_not() {
    for head in ["if (x)", "for (;;)", "while (x)", "switch (x)"] {
        assert_eq!(
            target_lines(&format!(
                "void f() {{\n {head}\n TARGET(x) {{\n TARGET();\n }}\n}}"
            )),
            [false, true]
        );
    }
    for head in ["else", "do"] {
        assert_eq!(
            target_lines(&format!(
                "void f() {{\n {head}\n TARGET(x) {{\n TARGET();\n }}\n}}"
            )),
            [false, true]
        );
    }
}

#[test]
fn initializer_struct_and_enum_braces_hold_no_statements() {
    for head in ["int a[] =", "struct s", "enum"] {
        assert_eq!(
            target_lines(&format!("{head} {{\n TARGET();\n}};")),
            [false]
        );
        assert_eq!(
            target_lines(&format!(
                "void f() {{\n {head} {{\n TARGET();\n }};\n TARGET();\n}}"
            )),
            [false, true]
        );
    }
}

#[test]
fn parentheses_and_brackets_exclude_statements() {
    for (open, close) in [("OUTER(", ");"), ("array[", "];")] {
        assert_eq!(
            target_lines(&format!(
                "void f() {{\n {open}\n TARGET()\n {close}\n TARGET();\n}}"
            )),
            [false, true]
        );
    }
}

#[test]
fn else_and_do_blocks_and_statement_expressions_hold_statements() {
    assert_eq!(target_lines("void f() {\n if (x) {} else {\n TARGET();\n }\n do {\n TARGET();\n } while (x);\n return ({\n TARGET();\n });\n}"), [true; 3]);
}

#[test]
fn a_label_and_each_statement_ending_allow_the_next_statement() {
    for previous in ["out:", "case 1:", "x();", "{}", "ASSERT(x)"] {
        assert_eq!(
            target_lines(&format!("void f() {{\n {previous}\n TARGET();\n}}")),
            [true]
        );
    }
    assert_eq!(
        target_lines("void f() {\n return x +\n TARGET()\n 0;\n}"),
        [false]
    );
}

#[test]
fn directives_comments_and_literals_do_not_change_bracket_state() {
    assert_eq!(target_lines("#define OPEN (\nvoid f() {\n /* ( */\n TARGET();\n const char *s = \"{(\";\n TARGET();\n}"), [true; 2]);
}

#[test]
fn an_open_conditional_branch_brace_does_not_hide_later_functions() {
    assert_eq!(target_lines("void f() {\n#if X\n if (x) {\n#else\n if (y) {\n#endif\n TARGET();\n }\n}\nvoid g() {\n TARGET();\n}"), [true; 2]);
}

#[test]
fn closing_a_brace_discards_delimiters_only_until_the_first_brace() {
    assert_eq!(target_lines("void f() {\n {\n#if X\n OUTER(\n#endif\n TARGET();\n }\n TARGET();\n}\nvoid g() {\n TARGET();\n}"), [false, true, true]);
}

#[test]
fn control_keywords_use_the_forks_ten_unit_lookback_and_word_boundary() {
    for (head, expected) in [
        ("if        (x)", false),
        ("if         (x)", true),
        ("notif(x)", true),
        ("x.if(x)", false),
    ] {
        assert_eq!(
            target_lines(&format!("void f() {{\n {head}\n TARGET();\n}}")),
            [expected],
            "{head}"
        );
    }
}

#[test]
fn else_and_do_require_a_word_boundary_in_the_five_unit_suffix() {
    for word in ["someelse", "undo"] {
        assert_eq!(
            target_lines(&format!("void f() {{\n {word} {{\n TARGET();\n }}\n}}")),
            [false]
        );
    }
}

#[test]
fn blank_lines_and_out_of_range_lines_are_false() {
    let statements = c_statement_lines(b"void f() {\r\n \t\r\n x();\r\n}\r\n");
    assert_eq!(statements, [false, false, true, true, false]);
    assert!(!statements.get(5).copied().unwrap_or(false));
    assert_eq!(c_statement_lines(b""), [false]);
}
