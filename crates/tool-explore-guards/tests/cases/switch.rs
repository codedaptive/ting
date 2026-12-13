use crate::guards::label;
#[test]
fn switch_cases_guard_statements_but_not_their_selectors() {
    for (language, source, guard) in [
        ("java", "class C { void f(int x) { switch (x) { case 7: run(); break; } } }", "x == 7"),
        ("swift", "func f(x: Int) {\n switch x {\n case 7:\n run()\n default: break\n }\n}", "x == 7"),
        ("kotlin", "fun f(x: Int) {\n when (x) {\n 7 -> run()\n else -> stop()\n }\n}", "x == 7"),
        ("javascript", "switch (x) { case 7: run(); }", "x === 7"),
        ("c", "void f() { switch (x) { case 7: run(); } }", "x == 7"),
        ("go", "package p\nfunc f() { switch x { case 7: run() } }", "x == 7"),
        ("python", "match x:\n    case 7:\n        run()", "x == 7"),
    ] {
        assert_eq!(label(language, source, "run()"), guard, "{language}");
        assert_eq!(label(language, source, "7"), "", "{language}");
    }
}

#[test]
fn default_branches_and_early_exits_are_distinct_from_conditional_returns() {
    assert_eq!(
        label("csharp", "class C { void F(string kind) { switch (kind) { default: run(); break; } } }", "run()"),
        "kind: default"
    );
    for (body, expected) in [("log(); return;", "!busy"), ("if (x) return;", ""), ("log();", "")] {
        let source = format!("function f() {{ if (busy) {{ {body} }} run(); }}");
        assert_eq!(label("typescript", &source, "run()"), expected);
    }
}
