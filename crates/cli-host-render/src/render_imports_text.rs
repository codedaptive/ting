//! `render_imports_text`: `imports`' JSON answer (server spec rule 63) as the lines `<program> imports`
//! prints.

use super::answer_word::answer_word;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. An `unsupported` answer is its words, and a `not_found` miss its
/// words. Otherwise `<file>`, `hash <hash>` and the `not_indexed` words when present. A stale file prints no
/// statements and is a `Stale:` line. Otherwise each statement is `<line>  <text>` (the text as written, its line
/// breaks kept), `    from <from>` with `from` as JSON (`"a"`, `""` or `null`) and `    names <names joined ", ">`;
/// with no statements, and the file indexed, the line is `No import statements found in <file>`.
pub fn render_imports_text(answer: &Value) -> String {
    let file = answer_word(answer, "file");
    let mut stale = Vec::new();
    let text = if let Some(words) = answer["unsupported"].as_str().or(answer["not_found"].as_str()) {
        format!("{words}\n")
    } else {
        let mut text = format!("{file}\nhash {}\n", answer_word(answer, "hash"));
        if let Some(words) = answer["not_indexed"].as_str() {
            text += &format!("{words}\n");
        }
        let statements = answer["imports"].as_array().map_or(&[][..], Vec::as_slice);
        if answer["stale"] == true {
            stale.push(file.to_string());
        } else if statements.is_empty() && answer.get("not_indexed").is_none() {
            text += &format!("No import statements found in {file}\n");
        } else {
            statements.iter().for_each(|statement| text += &statement_text(statement));
        }
        text
    };
    text + &xiu_state_lines(&stale, answer)
}

/// One statement's three lines.
fn statement_text(statement: &Value) -> String {
    let names: Vec<&str> = statement["names"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    format!(
        "{}  {}\n    from {}\n    names {}\n",
        statement["line"],
        answer_word(statement, "text"),
        statement["from"],
        names.join(", ")
    )
}
