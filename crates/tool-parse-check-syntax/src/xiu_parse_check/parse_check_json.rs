//! `parse_check_json`: the JSON `parse_check` answers.

use extract_check::{ParseCheckAnswer, UnsupportedReason};
use serde_json::{json, Value};

/// `{"parses": true}`, or `{"parses": false, "errors": [{"line", "col", "message"}, ...]}` with the errors as
/// `parse_check` gives them (server spec rule 37). A file with no tree to check answers `parses: false`, no
/// errors, and why in plain words under `unsupported`.
pub fn parse_check_json(answer: &ParseCheckAnswer) -> Value {
    match answer {
        ParseCheckAnswer::Parses => json!({"parses": true}),
        ParseCheckAnswer::Errors(errors) => json!({
            "parses": false,
            "errors": errors
                .iter()
                .map(|error| json!({"line": error.line, "col": error.col, "message": error.message}))
                .collect::<Vec<Value>>()
        }),
        ParseCheckAnswer::NoTree => unsupported("The parser gave no tree for this file."),
        ParseCheckAnswer::Unsupported(UnsupportedReason::NotParsed) => {
            unsupported("Ting does not parse this kind of file.")
        }
        ParseCheckAnswer::Unsupported(UnsupportedReason::SeveralTrees) => {
            unsupported("Ting reads this kind of file as several parts, not with one grammar.")
        }
    }
}

/// The answer for a file with no tree to check, with why in plain words.
fn unsupported(why: &str) -> Value {
    json!({"parses": false, "errors": [], "unsupported": why})
}
