use extract_check::{parse_check, ParseCheckAnswer, ParseError, UnsupportedReason};
use std::collections::HashMap;

fn run_rows<T>(rows: &[T], path: impl Fn(&T) -> &str, check: impl Fn(&T) + std::panic::RefUnwindSafe)
where
    T: std::panic::RefUnwindSafe,
{
    let mut failed = Vec::new();
    for row in rows {
        let name = path(row);
        if std::panic::catch_unwind(|| check(row)).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn parse_check_clean_and_unsupported_sources() {
    use UnsupportedReason::{NotParsed, SeveralTrees};
    let overrides = HashMap::from([
        (".custom".to_string(), ::shared_model::Language::Python),
        (".cfq".to_string(), ::shared_model::Language::Cfquery),
    ]);
    let rows = [
        ("a.c", "int x = 1;\n", ParseCheckAnswer::Parses),
        ("preparse.c", "static int __init audit_init(void) { return 0; }\n", ParseCheckAnswer::Parses),
        ("a.cpp", "int x = 1;\n", ParseCheckAnswer::Parses),
        ("preparse.cpp", "class A {\nQ_SIGNALS:\nvoid f();\n};\n", ParseCheckAnswer::Parses),
        ("a.cs", "class C {}\n", ParseCheckAnswer::Parses),
        ("directive.cs", "#if )\nclass C {}\n#endif\n", ParseCheckAnswer::Parses),
        ("a.kt", "fun f() {}\n", ParseCheckAnswer::Parses),
        ("preparse.kt", "fun f() = 0..<10\n", ParseCheckAnswer::Parses),
        ("a.ts", "const x: number = 1;\n", ParseCheckAnswer::Parses),
        ("a.tsx", "const x = <div />;\n", ParseCheckAnswer::Parses),
        ("a.js", "const x = 1;\n", ParseCheckAnswer::Parses),
        ("a.jsx", "const x = <div />;\n", ParseCheckAnswer::Parses),
        ("a.py", "x = 1\n", ParseCheckAnswer::Parses),
        ("a.rs", "fn f() {}\n", ParseCheckAnswer::Parses),
        ("a.go", "package main\n", ParseCheckAnswer::Parses),
        ("a.java", "class A {}\n", ParseCheckAnswer::Parses),
        ("a.swift", "func f() {}\n", ParseCheckAnswer::Parses),
        ("a.lua", "local x = 1\n", ParseCheckAnswer::Parses),
        ("a.luau", "local x = 1\n", ParseCheckAnswer::Parses),
        ("a.rb", "x = 1\n", ParseCheckAnswer::Parses),
        ("a.php", "<?php $x = 1;\n", ParseCheckAnswer::Parses),
        ("a.r", "x <- 1\n", ParseCheckAnswer::Parses),
        ("a.cfq", "SELECT * FROM pages\n", ParseCheckAnswer::Parses),
        ("a.scala", "object A {}\n", ParseCheckAnswer::Parses),
        ("a.dart", "void f() {}\n", ParseCheckAnswer::Parses),
        ("a.erl", "-module(a).\n", ParseCheckAnswer::Parses),
        ("a.tf", "x = 1\n", ParseCheckAnswer::Parses),
        ("a.nix", "{}\n", ParseCheckAnswer::Parses),
        ("a.sol", "contract A {}\n", ParseCheckAnswer::Parses),
        ("a.pas", "program A; begin end.\n", ParseCheckAnswer::Parses),
        ("a.m", "@interface A\n@end\n", ParseCheckAnswer::Parses),
        ("a.ets", "struct A {}\n", ParseCheckAnswer::Parses),
        ("a.cfs", "function f() {}\n", ParseCheckAnswer::Parses),
        ("a.cfc", "component {}\n", ParseCheckAnswer::Parses),
        ("a.vb", "Class A\nEnd Class\n", ParseCheckAnswer::Parses),
        ("a.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           STOP RUN.\n", ParseCheckAnswer::Parses),
        ("App.vue", "<template />", ParseCheckAnswer::Unsupported(SeveralTrees)),
        ("a.dfm", "object A: TForm\nend\n", ParseCheckAnswer::Unsupported(SeveralTrees)),
        ("tags.cfm", "<cfcomponent></cfcomponent>", ParseCheckAnswer::Unsupported(SeveralTrees)),
        ("a.yaml", "x: 1\n", ParseCheckAnswer::Unsupported(NotParsed)),
        ("a.custom", "x = 1\n", ParseCheckAnswer::Parses),
    ];
    run_rows(&rows, |row| row.0, |(path, source, expected)| {
        let selected = matches!(*path, "a.custom" | "a.cfq").then_some(&overrides);
        assert_eq!(&parse_check(path, source, selected, None), expected, "{path}");
    });
}

#[test]
fn parse_check_broken_sources() {
    // TypeScript-family rows pin only that errors are reported: the kernel move could shift the grammar's recovery positions.
    let rows = [
        ("a.c", "int x = 1;\n  )\n", Some(2), Some(2)),
        ("a.cpp", "int x = 1;\n  )\n", Some(2), Some(2)),
        ("a.cs", "class C {}\n  )\n", Some(2), Some(2)),
        ("a.kt", "fun f() {}\n  )\n", Some(2), Some(2)),
        ("a.ts", "const x: number = 1;\n)\n", None, None),
        ("a.tsx", "const x = <div />;\n)\n", None, None),
        ("a.js", "const x = 1;\n)\n", None, None),
        ("a.jsx", "const x = <div />;\n)\n", None, None),
        ("a.py", "x = 1\n  )\n", Some(2), Some(2)),
        ("a.rs", "fn f() {}\n  )\n", Some(2), Some(2)),
        ("a.go", "package main\n  )\n", Some(2), Some(2)),
        ("a.java", "class A {}\n  )\n", Some(2), Some(2)),
        ("a.swift", "func f() {}\n  )\n", Some(2), Some(2)),
        ("a.lua", "local x = 1\n  )\n", Some(2), Some(2)),
        ("a.luau", "local x = 1\n  )\n", Some(2), Some(2)),
        ("a.rb", "x = 1\n  )\n", Some(2), Some(2)),
        ("a.php", "<?php $x = 1;\n  )\n", Some(2), Some(2)),
        ("a.r", "x <- 1\n  )\n", Some(2), Some(2)),
        ("a.cfq", "SELECT #)#\n", Some(1), Some(8)),
        ("a.scala", "object A {}\n  )\n", Some(2), Some(2)),
        ("a.dart", "void f() {}\n  )\n", Some(2), Some(2)),
        ("a.erl", "-module(a).\n  )\n", Some(2), Some(2)),
        ("a.tf", "x = 1\n  )\n", Some(2), Some(2)),
        ("a.nix", "{}\n  )\n", Some(2), Some(2)),
        ("a.sol", "contract A {}\n  )\n", Some(2), Some(2)),
        ("a.pas", "program A; begin end.\n  )\n", Some(2), Some(2)),
        ("a.m", "@interface A\n@end\n  )\n", Some(3), Some(2)),
        ("a.ets", "struct A {}\n  )\n", Some(2), Some(2)),
        ("a.cfs", "function f() {}\n  )\n", Some(2), Some(2)),
        ("a.cfc", "component {}\n  )\n", Some(2), Some(2)),
        ("a.vb", "Class A\nEnd Class\n  )\n", Some(3), Some(2)),
        ("a.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           GOBBLEDYGOOK @.\n           STOP RUN.\n", Some(4), Some(11)),
    ];
    let overrides = HashMap::from([(".cfq".to_string(), ::shared_model::Language::Cfquery)]);
    run_rows(&rows, |row| row.0, |(path, source, line, col)| {
        let selected = (*path == "a.cfq").then_some(&overrides);
        let answer = parse_check(path, source, selected, None);
        let ParseCheckAnswer::Errors(errors) = answer else {
            panic!("{path}: expected errors, got {answer:?}");
        };
        let first = errors.first().unwrap_or_else(|| panic!("{path}: empty errors"));
        if let Some(line) = line {
            assert_eq!(first.line, *line, "{path}: {errors:?}");
        }
        if let Some(col) = col {
            assert_eq!(first.col, *col, "{path}: {errors:?}");
        }
    });
}

#[test]
fn parse_check_missing_and_document_order() {
    let rows = [
        ("unicode.rs", "fn f() { let s = \"é😀\" }\n", vec![ParseError { line: 1, col: 22, message: "missing \";\"".into() }]),
        ("nested.py", "def f(:\n    x = (1,\n", vec![
            ParseError { line: 1, col: 0, message: "syntax error".into() },
            ParseError { line: 1, col: 6, message: "syntax error".into() },
        ]),
        ("missing.c", "int x = 1\nint y = 2;\n", vec![ParseError { line: 1, col: 9, message: "missing \";\"".into() }]),
        ("ordered.py", "x = 1\n)\ny = 2\n)\n", vec![
            ParseError { line: 2, col: 0, message: "syntax error".into() },
            ParseError { line: 4, col: 0, message: "syntax error".into() },
        ]),
    ];
    run_rows(&rows, |row| row.0, |(path, source, errors)| {
        assert_eq!(parse_check(path, source, None, None), ParseCheckAnswer::Errors(errors.clone()), "{path}");
    });
}
