//! A Python line with the contents of its string literals blanked.

use super::python_string_close;

/// `line` with the contents of its string literals blanked, quotes kept, so a string never reads as code:
/// `log("a: return b")` holds no `return` (fork `pythonBlankStrings`, name-matcher.ts:28074-28086). A backslash in a
/// string skips the next character; a quote left open blanks the rest of the line (a triple-quoted string
/// continuing below). This is not `resolve`'s `python::module_scope::blank_python_strings`, a different fork function.
pub fn python_blank_string_contents(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = chars.clone();
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if chars[i] != '"' && chars[i] != '\'' {
            i += 1;
            continue;
        }
        let (close, q) = python_string_close(&chars, i);
        for slot in out.iter_mut().take(close.min(n)).skip(i + q) {
            *slot = ' ';
        }
        i = (close + q).min(n);
    }
    out.into_iter().collect()
}
