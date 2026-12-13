//! `split_cpp_arguments`: a C++ argument or parameter list split at its top-level commas.

/// Where the string or character literal opened at `at` closes: the index of its closing quote, past a `\` escape;
/// `b.len()` or past it when the literal never closes.
fn literal_end(b: &[u8], at: usize) -> usize {
    let mut j = at + 1;
    while j < b.len() && b[j] != b[at] {
        j += if b[j] == b'\\' { 2 } else { 1 };
    }
    j
}

/// Where the template argument list the `<` at `at` opens closes: the index of its `>`, or `None` when the `<`
/// compares or shifts. A template's `<` is written right after a name, and its `>` comes before the bracket around it
/// closes, so `{"declare", x<0 ? a : b}` stays one argument (fork `cppTemplateArgumentsEnd`,
/// name-matcher.ts:33101-33128).
fn template_arguments_end(b: &[u8], at: usize) -> Option<usize> {
    let after_name = at.checked_sub(1).is_some_and(|i| b[i].is_ascii_alphanumeric() || b[i] == b'_');
    if !after_name || matches!(b.get(at + 1), Some(b'<' | b'=')) {
        return None;
    }
    let (mut angles, mut others) = (0usize, 0usize);
    let mut i = at;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => i = literal_end(b, i),
            b'(' | b'[' | b'{' => others += 1,
            b')' | b']' | b'}' => others = others.checked_sub(1)?,
            _ if others > 0 => {}
            b'<' => angles += 1,
            b'>' if b[i - 1] != b'-' => {
                // `angles` is at least 1 here: the scan starts at the `<` and stops when it returns to 0.
                angles -= 1;
                if angles == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// `text` split at its top-level commas, each piece trimmed and an empty last piece dropped: `a, f(b, c), d<e, f>` gives
/// `a`, `f(b, c)` and `d<e, f>`. A comma inside brackets, a string or character literal, or a template argument list
/// (a `<` right after a name, closed by its `>`) does not split (fork name-matcher.ts `splitCppTopLevel`, :33074-33099).
pub fn split_cpp_arguments(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0usize;
    // Where each template argument list open around the current character closes.
    let mut closes: Vec<usize> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => i = literal_end(b, i),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'<' => closes.extend(template_arguments_end(b, i)),
            b'>' if closes.last() == Some(&i) => {
                closes.pop();
            }
            b',' if depth == 0 && closes.is_empty() => {
                out.push(text[start..i].trim().to_owned());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let rest = text.get(start..).unwrap_or_default().trim();
    if !rest.is_empty() {
        out.push(rest.to_owned());
    }
    out
}
