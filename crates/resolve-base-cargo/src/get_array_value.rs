//! `get_array_value`: the text of a TOML key's array value.

/// Whether `key` stands at `i` of `section` as a word (`\bkey\b`), followed by optional spaces and `=`; the offset past
/// the `=` when it does.
fn key_at(section: &str, i: usize, key: &str) -> Option<usize> {
    let b = section.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let end = i + key.len();
    let bounded = (i == 0 || !word(b[i - 1])) && b.get(end).is_none_or(|&c| !word(c));
    if !section[i..].starts_with(key) || !bounded {
        return None;
    }
    let rest = section[end..].trim_start();
    rest.starts_with('=').then(|| section.len() - rest.len() + 1)
}

/// The text between the brackets of `key = [ … ]` in `section` (the fork's `getArrayValue`): nested brackets and
/// quoted brackets kept inside; `None` when the key is absent, its value is no array, or the array never closes.
pub(super) fn get_array_value(section: &str, key: &str) -> Option<String> {
    let after = (0..section.len())
        .filter(|&i| section.is_char_boundary(i))
        .find_map(|i| key_at(section, i, key))?;
    let rest = section[after..].trim_start();
    let body = rest.strip_prefix('[')?;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 1;
    for (i, ch) in body.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(body[..i].to_string());
                }
            }
            _ => {}
        }
    }
    None
}
