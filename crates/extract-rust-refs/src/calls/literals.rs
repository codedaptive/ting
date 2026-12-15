/// The end of a block comment opened at `at`; block comments nest. Walks bytes, since a comment may hold any text.
pub(crate) fn block_comment_end(source: &str, at: usize) -> usize {
    let bytes = source.as_bytes();
    let mut depth = 0;
    let mut cursor = at;
    while cursor < bytes.len() {
        if bytes[cursor..].starts_with(b"/*") {
            depth += 1;
            cursor += 2;
        } else if bytes[cursor..].starts_with(b"*/") {
            depth -= 1;
            cursor += 2;
            if depth == 0 {
                return cursor;
            }
        } else {
            cursor += 1;
        }
    }
    source.len()
}

/// The byte just past the quoted literal starting at `at`, with its `b`, `c` or `r` prefix, when one starts there.
/// `None` for anything else: a plain name (`b`, `r`, `r#type`), a lifetime (`'a`) or a lone quote. An unclosed
/// string runs to the end of the source.
pub(crate) fn quoted_literal_end(source: &str, at: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut quote = at;
    if matches!(bytes[quote], b'b' | b'c') {
        quote += 1;
    }
    if bytes.get(quote) == Some(&b'r') {
        return raw_string_end(source, quote + 1);
    }
    match bytes.get(quote) {
        Some(b'"') => Some(escaped_string_end(bytes, quote + 1)),
        Some(b'\'') => char_end(source, quote),
        _ => None,
    }
}

/// `r"…"`, `r#"…"#`: no escapes; it ends at a quote followed by as many `#` as opened it.
fn raw_string_end(source: &str, after_r: usize) -> Option<usize> {
    let hashes = source.as_bytes()[after_r..]
        .iter()
        .take_while(|&&byte| byte == b'#')
        .count();
    let open = after_r + hashes;
    if source.as_bytes().get(open) != Some(&b'"') {
        return None;
    }
    let closing = format!("\"{}", "#".repeat(hashes));
    Some(
        source[open + 1..]
            .find(&closing)
            .map_or(source.len(), |found| open + 1 + found + closing.len()),
    )
}

fn escaped_string_end(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return at + 1,
            _ => at += 1,
        }
    }
    bytes.len()
}

/// `'x'`, `'é'`, `'\''`, `'\u{1F600}'`. A quote whose next character is not followed by a closing quote is a
/// lifetime or label (`'a`, `'outer:`), not a char.
fn char_end(source: &str, quote: usize) -> Option<usize> {
    let rest = &source[quote + 1..];
    if rest.starts_with('\\') {
        return rest
            .get(2..)?
            .find('\'')
            .map(|found| quote + 1 + 2 + found + 1);
    }
    let after = quote + 1 + rest.chars().next()?.len_utf8();
    (source.as_bytes().get(after) == Some(&b'\'')).then_some(after + 1)
}
