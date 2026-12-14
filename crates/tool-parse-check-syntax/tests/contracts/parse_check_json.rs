use tool_parse_check_syntax::xiu_parse_check::parse_check_json;
use extract_check::{ParseCheckAnswer, ParseError, UnsupportedReason};
use serde_json::json;

#[test]
fn zut_parse_check_json() {
    let rows = [
        ("parses", ParseCheckAnswer::Parses, json!({"parses": true})),
        (
            "errors in order",
            ParseCheckAnswer::Errors(vec![
                ParseError { line: 7, col: 12, message: "missing \";\"".into() },
                ParseError { line: 3, col: 0, message: "syntax error".into() },
            ]),
            json!({"parses": false, "errors": [
                {"line": 7, "col": 12, "message": "missing \";\""},
                {"line": 3, "col": 0, "message": "syntax error"}
            ]}),
        ),
        ("no tree", ParseCheckAnswer::NoTree, json!({"parses": false, "errors": [], "unsupported": "The parser gave no tree for this file."})),
        ("not parsed", ParseCheckAnswer::Unsupported(UnsupportedReason::NotParsed), json!({"parses": false, "errors": [], "unsupported": "Ting does not parse this kind of file."})),
        ("several trees", ParseCheckAnswer::Unsupported(UnsupportedReason::SeveralTrees), json!({"parses": false, "errors": [], "unsupported": "Ting reads this kind of file as several parts, not with one grammar."})),
    ];
    let failures: Vec<_> = rows.iter().filter_map(|(name, answer, expected)| {
        let actual = parse_check_json(answer);
        (actual != *expected).then(|| format!("{name}: expected {expected}, got {actual}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
