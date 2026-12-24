// codechi:test zit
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

#[test]
fn zz_probe_swift_trees() {
    let inputs = [
        "let = 4",
        "let = 4\nfunc f() {\n    let = 5\n}\n",
        "func f() {\n    let = 5\n}\nlet = 4\n",
        "func f() {\n    if true {\n        let = 5\n    }\n}\nlet = 4\n",
        "let = 4\nlet = 5\n",
        "class C {\n    func f() {\n        let = 5\n    }\n}\nlet = 4\n",
    ];
    let grammar = ::kernel::langs::grammar_for("swift").expect("kernel grammar");
    let mut out = String::new();
    for text in inputs {
        let mut parser = ::tree_sitter::Parser::new();
        parser.set_language(&grammar).unwrap();
        let tree = parser.parse(text, None).unwrap();
        out.push_str(&format!("=== {text:?}\n{}\n", tree.root_node().to_sexp()));
        let mut cursor = tree.walk();
        loop {
            let n = cursor.node();
            out.push_str(&format!(
                "{}{} {:?} has_error={} err={} miss={}\n",
                "  ".repeat(cursor.depth() as usize),
                n.kind(),
                n.start_position(),
                n.has_error(),
                n.is_error(),
                n.is_missing()
            ));
            if cursor.goto_first_child() {
                continue;
            }
            let mut done = false;
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    done = true;
                    break;
                }
            }
            if done {
                break;
            }
        }
        out.push_str(&format!("answer: {:?}\n", check_parse(grammar.clone(), text, Utf8)));
    }
    panic!("PROBE\n{out}");
}
