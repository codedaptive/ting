/// The offset just past the run of `[\w$]` units (the fork's `IDENT_CHAR`) starting at `at` in `s`, not past `end`.
pub(crate) fn ident_end(s: &[u8], mut at: usize, end: usize) -> usize {
    while at < end && (s[at].is_ascii_alphanumeric() || s[at] == b'_' || s[at] == b'$') {
        at += 1;
    }
    at
}

/// Every identifier in `text` (a `js_view`), in order, as the global regex finds them: a run starting at an
/// identifier start and running over `[\w$]`. A digit does not start one, so `9x` gives `x`.
pub(crate) fn identifiers(text: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if is_ident_start(text.get(i)) {
            let end = ident_end(text, i, text.len());
            out.push(String::from_utf8_lossy(&text[i..end]).into_owned());
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// Whether `b` may start a JavaScript identifier as the fork reads one: `[A-Za-z_$]`. A `None` (past the text)
/// may not.
pub(crate) fn is_ident_start(b: Option<&u8>) -> bool {
    b.is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_' || b == b'$')
}

/// Words that can stand before `(` without being a call.
pub(crate) const JS_KEYWORDS: [&str; 40] = [
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "return", "throw", "try",
    "catch", "finally", "function", "class", "new", "delete", "typeof", "void", "instanceof", "in", "of", "var",
    "let", "const", "this", "super", "import", "export", "await", "async", "yield", "with", "debugger", "true",
    "false", "null", "undefined",
];

/// The keywords that end an operand, as an identifier does, so a `/` after one is division.
pub(crate) const VALUE_KEYWORDS: [&str; 6] = ["this", "super", "true", "false", "null", "undefined"];
