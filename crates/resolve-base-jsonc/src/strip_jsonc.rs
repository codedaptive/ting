//! `strip_jsonc`: JSON with comments and trailing commas made plain JSON.

use std::sync::OnceLock;

use regex::Regex;

/// Strips `//` and `/* */` comments and trailing commas so a tsconfig with VS Code-style annotations parses (fork
/// `stripJsonc`). It tracks string context, so a URL inside a string value (`"https://cdn.example.com"`) survives.
pub fn strip_jsonc(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let (mut i, mut in_string) = (0, false);
    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        if in_string {
            out.push(ch);
            if ch == '\\' && next.is_some() {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            in_string = ch != '"';
            i += 1;
        } else if ch == '"' {
            in_string = true;
            out.push(ch);
            i += 1;
        } else if ch == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
        } else {
            out.push(ch);
            i += 1;
        }
    }
    static TRAILING_COMMA: OnceLock<Regex> = OnceLock::new();
    let re = TRAILING_COMMA.get_or_init(|| Regex::new(r",(\s*[}\]])").expect("static pattern"));
    re.replace_all(&out, "$1").into_owned()
}
