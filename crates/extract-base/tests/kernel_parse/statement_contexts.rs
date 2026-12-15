use extract_base::kernel_parse::extract_file;
use shared_model::Language;

fn parses(lines: &[&str]) {
    let source = lines.join("\n");
    if let Err(e) = extract_file("t.c", &source, Language::C) {
        panic!("{e:?}\n{source}");
    }
}

#[test]
fn the_block_of_an_else_a_do_a_case_and_a_statement_expression_parses_without_an_error() {
    parses(&[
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
    ]);
}

#[test]
fn the_body_of_a_control_statement_parses_without_an_error() {
    parses(&[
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
    ]);
}

#[test]
fn where_no_statement_can_stand_parses_without_an_error() {
    // In an initializer.
    parses(&[
        "static const int table[] = {",
        "    entry(a)",
        "    entry(b)",
        "    last",
        "};",
        "",
    ]);
    // In a struct's or an enum's body.
    parses(&["struct s {", "    members(a)", "    int x;", "};", ""]);
    parses(&["enum e {", "    values(a)", "    last", "};", ""]);
    // In a function, in an initializer again.
    parses(&[
        "void f(void) {",
        "    int t[] = {",
        "        entry(a)",
        "        entry(b)",
        "        last",
        "    };",
        "    (void)t;",
        "}",
        "",
    ]);
    // In the arguments of another macro.
    parses(&[
        "void f(void) {",
        "    OUTER(",
        "        inner(a)",
        "        inner(b)",
        "        last",
        "    );",
        "}",
        "",
    ]);
    // In an expression over lines.
    parses(&[
        "int f(int a, int b) {",
        "    return a +",
        "        tail(a)",
        "        b;",
        "}",
        "",
    ]);
}
