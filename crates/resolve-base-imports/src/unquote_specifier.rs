//! `unquote_specifier`: a string-named specifier's name, unquoted and unescaped.

/// The name without its quotes, escapes decoded (`\n`, `é`, `\u{1f600}`, `\x41`; any other escaped character is
/// itself). A name that is not quoted is returned as is.
pub(super) fn unquote_specifier(name: &str) -> String {
    if !name.starts_with(['"', '\'']) || name.chars().count() < 2 {
        return name.to_string();
    }
    let inner: Vec<char> = name[1..name.len() - 1].chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < inner.len() {
        if inner[i] != '\\' || i + 1 >= inner.len() {
            out.push(inner[i]);
            i += 1;
            continue;
        }
        let (decoded, used) = decode_escape(&inner[i + 1..]);
        out.push_str(&decoded);
        i += 1 + used;
    }
    out
}

/// One escape's text and how many characters after the backslash it used.
fn decode_escape(rest: &[char]) -> (String, usize) {
    let hex_run = |from: usize, len: usize| -> Option<String> {
        let run: String = rest.get(from..from + len)?.iter().collect();
        run.chars().all(|c| c.is_ascii_hexdigit()).then_some(run)
    };
    let as_char = |hex: &str| u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
    match rest[0] {
        'u' if rest.get(1) == Some(&'{') => {
            let digits: String = rest[2..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            let closed = rest.get(2 + digits.len()) == Some(&'}');
            match (closed && !digits.is_empty(), as_char(&digits)) {
                (true, Some(c)) => (c.to_string(), 3 + digits.len()),
                _ => ("u".into(), 1),
            }
        }
        'u' => hex_run(1, 4)
            .and_then(|h| as_char(&h))
            .map_or(("u".into(), 1), |c| (c.to_string(), 5)),
        'x' => hex_run(1, 2)
            .and_then(|h| as_char(&h))
            .map_or(("x".into(), 1), |c| (c.to_string(), 3)),
        'n' => ("\n".into(), 1),
        't' => ("\t".into(), 1),
        'r' => ("\r".into(), 1),
        'b' => ("\u{8}".into(), 1),
        'f' => ("\u{c}".into(), 1),
        'v' => ("\u{b}".into(), 1),
        '0' => ("\0".into(), 1),
        other => (other.to_string(), 1),
    }
}
