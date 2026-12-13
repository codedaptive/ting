//! A Python method's signature, possibly over several lines.

use ::resolve_base::python::text::{python_line_at, PYTHON_HEADER_END};

/// The signature of the `def` on 1-based line `ln`: its trimmed text, joined after a space with each next line
/// trimmed until it ends `):` or `) -> T:` or line `end` is reached (fork name-matcher.ts:28296-28299).
pub(crate) fn python_method_signature(lines: &[String], ln: usize, end: usize) -> String {
    let mut signature = python_line_at(lines, ln).trim().to_string();
    let mut k = ln;
    while k < end && !PYTHON_HEADER_END.as_ref().is_some_and(|re| re.is_match(&signature)) {
        signature.push(' ');
        signature.push_str(python_line_at(lines, k + 1).trim());
        k += 1;
    }
    signature
}
