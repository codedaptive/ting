//! `quoted_paren_close`: the `)` closing a `(`, string and character literals skipped, as the fork's blanks scan.

/// The offset of the `)` that closes the `(` at `open` in `text`, or None when the text ends first. A `"` or `'`
/// starts a literal that runs to the same quote, a `\` skipping the unit after it; the literal may cross lines.
/// This is the loop the fork writes out in `blankCppAnnotationMacroCalls`, `blankCppInlineAnnotationMacros`,
/// `blankCStatementMacroCalls` and `blankCFileScopePrefixedDeclMacros`.
pub fn quoted_paren_close(text: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0isize;
    let mut i = open;
    while i < text.len() {
        let c = text[i];
        if c == b'"' || c == b'\'' {
            i += 1;
            while i < text.len() && text[i] != c {
                if text[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            continue;
        }
        if c == b'(' {
            depth += 1;
        } else if c == b')' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}
