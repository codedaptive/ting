//! The bytes of one Python line that sit outside its quoted strings.

/// Each byte of `text` outside a single-line string, with its index: the scan the fork's `pythonStatementStarts`,
/// `pythonAssignment` and `pythonConstructorCall` share (name-matcher.ts:580-581, :617-618, :1468-1469). A `"` or `'`
/// opens a string that the same quote closes; inside it a `\` hides the byte after it. Quotes themselves are not
/// yielded. Every byte the callers look for is ASCII, so walking bytes reads the same as the fork's walk over
/// characters: a byte of a multi-byte character never equals one.
pub fn python_code_bytes(text: &str) -> impl Iterator<Item = (usize, u8)> + '_ {
    let mut quote = None;
    let mut escaped = false;
    text.bytes().enumerate().filter(move |&(_, c)| {
        if escaped {
            escaped = false;
            return false;
        }
        match quote {
            Some(q) => {
                escaped = c == b'\\';
                if c == q {
                    quote = None;
                }
                false
            }
            None if c == b'"' || c == b'\'' => {
                quote = Some(c);
                false
            }
            None => true,
        }
    })
}
