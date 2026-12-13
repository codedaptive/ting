//! `rust_type_text_at`: a field or argument's written type up to its own separator.

pub fn rust_type_text_at(text: &str) -> &str {
    let mut depth = 0;
    for (i, c) in text.bytes().enumerate() {
        match c {
            b'<' | b'(' | b'[' => depth += 1,
            b'>' if text.as_bytes().get(i.wrapping_sub(1)) != Some(&b'-') => {
                depth = (depth - 1).max(0)
            }
            b')' | b']' | b',' | b'=' | b';' | b'{' if depth == 0 => return text[..i].trim(),
            b')' | b']' => depth -= 1,
            _ => {}
        }
    }
    text.trim()
}
