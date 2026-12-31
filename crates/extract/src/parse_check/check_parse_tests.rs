// codechi:test zut
use super::check_parse::check_parse;
use super::{ParseCheckAnswer, ParseError};
use ::extract_base::tree_sitter::ParseEncoding::{Utf16, Utf8};

fn error(line: u32, col: u32, message: &str) -> ParseError {
    ParseError { line, col, message: message.to_string() }
}

#[test]
fn check_parse_reports_error_and_missing_nodes() {
    let rows = [
        ("python", "x = 1\n", ParseCheckAnswer::Parses),
        ("rust", "fn f() {}\n", ParseCheckAnswer::Parses),
        ("python", "x = 1\n)\n", ParseCheckAnswer::Errors(vec![error(2, 0, "syntax error")])),
        // "é" is two UTF-8 bytes and one UTF-16 unit, "😀" four bytes and two units: the string ends at unit 22.
        ("rust", "fn f() { let s = \"é😀\" }\n", ParseCheckAnswer::Errors(vec![error(1, 22, "missing \";\"")])),
        // An error node starts at "def", column 0, and a second error node, the stray ":" at column 6, sits inside it.
        (
            "python",
            "def f(:\n    x = (1,\n",
            ParseCheckAnswer::Errors(vec![error(1, 0, "syntax error"), error(1, 6, "syntax error")]),
        ),
        ("swift", "let = 4", ParseCheckAnswer::Errors(vec![error(1, 3, "syntax error")])),
        (
            "swift",
            "let = 4\nfunc f() {\n    let = 5\n}\n",
            ParseCheckAnswer::Errors(vec![error(1, 3, "syntax error"), error(3, 7, "syntax error")]),
        ),
        (
            "swift",
            "let = 4\nlet = 5\n",
            ParseCheckAnswer::Errors(vec![error(1, 3, "syntax error"), error(2, 3, "syntax error")]),
        ),
        (
            "swift",
            "let x = )\nlet = 4\n",
            ParseCheckAnswer::Errors(vec![error(1, 6, "syntax error"), error(2, 3, "syntax error")]),
        ),
    ];
    let mut failed = Vec::new();
    for (language, text, expected) in &rows {
        let grammar = ::kernel::langs::grammar_for(language).expect("kernel grammar");
        for encoding in [Utf8, Utf16] {
            let answer = check_parse(grammar.clone(), text, encoding);
            if &answer != expected {
                failed.push(format!("{language} {encoding:?} {text:?}: {answer:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
