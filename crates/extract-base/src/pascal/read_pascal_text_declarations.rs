//! The declarations Pascal source text makes before a routine's body (the fork's readPascalTextDeclarations,
//! tree-sitter.ts:10030-10050).

use crate::pascal::{PASCAL_JS_SPACE, PASCAL_ROUTINE_TYPE, PASCAL_TEXT_HEADER};
use crate::syntax::is_js_whitespace;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `/^\s*(?:begin|asm)\b/i`: the line a body starts on. `\b` after an ASCII word is a non-word character or the end.
static BODY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"^{PASCAL_JS_SPACE}*(?i-u:begin|asm)(?:[^A-Za-z0-9_]|$)"))
        .unwrap_or_else(|err| panic!("invalid Pascal body regex: {err}"))
});

/// `/\{[^}]*\}|\(\*[\s\S]*?\*\)|\/\/[^\n]*/g`: a brace, paren-star or line comment.
static COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\{[^}]*\}|\(\*(?s:.)*?\*\)|//[^\n]*").unwrap_or_else(|err| panic!("invalid Pascal comment regex: {err}"))
});

/// `/([A-Za-z_]\w*(?:\s*,\s*[A-Za-z_]\w*)*)\s*:(?!=)\s*([A-Za-z_][\w.]*)?/g` with the lookahead as group 2: a match
/// whose `:` is followed by `=` is no declaration, and the search goes on after the `=`.
static DECLARATION: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    let name = "[A-Za-z_][A-Za-z0-9_]*";
    Regex::new(&format!(
        r"({name}(?:{s}*,{s}*{name})*){s}*:(=)?{s}*([A-Za-z_][A-Za-z0-9_.]*)?"
    ))
    .unwrap_or_else(|err| panic!("invalid Pascal declaration regex: {err}"))
});

/// Each `a, b: TType` from line `from` on (`text` its part not yet read) up to a body, the next routine header or
/// 200 lines on, into `locals`: lowercased names to the type's last dotted part, `PASCAL_ROUTINE_TYPE` for a routine
/// type written out (`procedure`, `function`, `reference`), `None` with no type name. Returns the text read with its
/// comments blanked to a space.
pub(crate) fn read_pascal_text_declarations(
    lines: &[String],
    from: usize,
    text: &str,
    locals: &mut HashMap<String, Option<String>>,
) -> String {
    let mut decl = text.to_string();
    for line in lines.iter().skip(from + 1).take(200) {
        if BODY.is_match(line) || PASCAL_TEXT_HEADER.is_match(line) {
            break;
        }
        decl.push('\n');
        decl.push_str(line);
    }
    let decl = COMMENT.replace_all(&decl, " ").into_owned();
    let mut at = 0;
    while let Some(d) = DECLARATION.captures_at(&decl, at) {
        if let Some(assign) = d.get(2) {
            at = assign.end();
            continue;
        }
        at = d.get(0).map_or(decl.len(), |m| m.end());
        let type_name = d.get(3).map(|t| match t.as_str() {
            routine
                if ["procedure", "function", "reference"]
                    .iter()
                    .any(|k| routine.eq_ignore_ascii_case(k)) =>
            {
                PASCAL_ROUTINE_TYPE.to_string()
            }
            written => written.rsplit('.').next().unwrap_or(written).to_string(),
        });
        for name in d.get(1).map_or("", |m| m.as_str()).split(',') {
            locals.insert(name.trim_matches(is_js_whitespace).to_lowercase(), type_name.clone());
        }
    }
    decl
}
