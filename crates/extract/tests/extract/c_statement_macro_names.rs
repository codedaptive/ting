// codechi:test rit
//! The fork's `c-statement-macro-names` test (4fdda779) through `extract_file`: a C macro used as a statement, with a
//! block or the next statement where its `;` would be, is still referenced by the function that writes it; and the
//! sources the fork parses without an error extract without a deferral (a parse error comes back as `Err`).

use ::extract::extract_file;
use ::shared::{EdgeKind, ExtractionResult, Language, ReferenceKind};

fn extract(source: &str) -> ExtractionResult {
    extract_file("t.c", source, Language::C).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The names of the nodes `function`'s `references` edges target, sorted (the fork's `macrosUsedBy`).
fn macros_used_by(source: &str, function: &str) -> Vec<String> {
    let result = extract(source);
    let holder = result
        .nodes
        .iter()
        .find(|n| n.name == function)
        .unwrap_or_else(|| panic!("no node {function}"));
    let name = |id: &str| {
        result
            .nodes
            .iter()
            .find(|n| n.id == id)
            .map_or_else(|| id.to_string(), |n| n.name.clone())
    };
    let mut names: Vec<String> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::References && e.source == holder.id)
        .map(|e| name(&e.target))
        .collect();
    names.sort();
    names
}

fn parses(lines: &[&str]) {
    let source = lines.join("\n");
    if let Err(e) = extract_file("t.c", &source, Language::C) {
        panic!("{e:?}\n{source}");
    }
}

#[test]
fn is_still_used_by_a_function_that_writes_it_before_a_block() {
    let source = [
        "#define TEST_CONTEXT(context) printf(\"%s\", context);",
        "int use(const char *s);",
        "int mstrTest(void) {",
        "    TEST_CONTEXT(\"Create simple short mstr\") {",
        "        use(\"foo\");",
        "    }",
        "    return 0;",
        "}",
        "",
    ]
    .join("\n");
    assert_eq!(macros_used_by(&source, "mstrTest"), ["TEST_CONTEXT"]);
    let calls: Vec<String> = extract(&source)
        .unresolved_references
        .into_iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name)
        .collect();
    assert!(calls.iter().any(|c| c == "use"), "{calls:?}");
}

#[test]
fn is_still_used_when_the_next_statement_stands_where_its_semicolon_would_be() {
    let source = [
        "#define XXH_ASSERT(c) ((void)0)",
        "int h(int len) {",
        "    int a = len;",
        "    XXH_ASSERT(a != 0)",
        "    {   int b = a;",
        "        return b;",
        "    }",
        "}",
        "",
    ]
    .join("\n");
    assert_eq!(macros_used_by(&source, "h"), ["XXH_ASSERT"]);
}

#[test]
fn is_still_used_in_a_run_of_them_each_without_its_semicolon() {
    let source = [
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
    assert_eq!(macros_used_by(&source, "h"), ["check_len"]);
}

const OVER_LINES: [&str; 27] = [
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
];

#[test]
fn is_still_used_over_lines_after_a_label_and_in_a_nested_block() {
    let source = OVER_LINES.join("\n");
    assert_eq!(macros_used_by(&source, "f"), ["EACH"]);
    assert_eq!(macros_used_by(&source, "g"), ["EACH"]);
}

#[test]
fn over_lines_after_a_label_and_in_a_nested_block_parses_without_an_error() {
    parses(&OVER_LINES);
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
