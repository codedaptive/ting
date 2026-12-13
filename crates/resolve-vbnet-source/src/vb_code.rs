//! `vb_code`: a VB.NET line's code, without its comment and with its string literals emptied.

use resolve_base_model::context::ResolutionContext;

/// A VB.NET line's code (fork `vbCode`, vbnet-receivers.ts:176-198): the line up to its comment (a `'`, `‘` or `’`
/// outside a string literal) or a `\r`, each string literal written as `""`. A doubled quote inside a literal is part
/// of it; an unclosed literal runs to the end of the line.
pub(crate) fn vb_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                while let Some(c) = chars.next() {
                    if c != '"' {
                        continue;
                    }
                    if chars.peek() != Some(&'"') {
                        break;
                    }
                    chars.next();
                }
                out.push_str("\"\"");
            }
            '\'' | '\u{2018}' | '\u{2019}' | '\r' => break,
            _ => out.push(ch),
        }
    }
    out
}

/// A file's lines, each as `vb_code` gives it (fork `codeLines`, vbnet-receivers.ts:200-212); empty when the file
/// cannot be read.
pub fn vb_code_lines(file: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.read_lines(file)
        .map(|lines| lines.iter().map(|line| vb_code(line)).collect())
        .unwrap_or_default()
}
