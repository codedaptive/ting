//! `rust_call_receiver_name`: the path and dotted words of a call receiver, read backwards without its arguments.

use resolve_base_cache::owned_captures;

fn matching_open(src: &[u8], end: usize) -> Option<usize> {
    let close = *src.get(end)?;
    let open = match close {
        b')' => b'(',
        b']' => b'[',
        b'}' => b'{',
        _ => return None,
    };
    let mut depth = 0;
    for i in (0..=end).rev() {
        if src[i] == close {
            depth += 1;
        } else if src[i] == open {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Arguments, brackets and macro `!` disappear, leaving `Command::new.short_flag`. As in the fork, a parenthesized
/// composite literal also exposes its type. An unbalanced argument list supplies no receiver evidence.
pub(crate) fn rust_call_receiver_name(text: &str) -> String {
    // Only the dot suffix consumes surrounding whitespace; otherwise a final space ends the backward reading.
    let src = owned_captures(r"\s*\.\s*$", text).map_or(text, |m| &text[..text.len() - m[0].len()]);
    let mut end = src.len();
    let mut out = String::new();
    while let Some(i) = end.checked_sub(1) {
        let ch = src.as_bytes()[i];
        if matches!(ch, b')' | b']' | b'}') {
            let Some(open) = matching_open(src.as_bytes(), i) else {
                return String::new();
            };
            if ch == b')' && out.is_empty() {
                if let Some(c) = owned_captures(
                    r"^\(\s*&?\s*([A-Za-z_][A-Za-z0-9_.]*)\s*\{",
                    &src[open..end],
                ) {
                    return c[1].clone();
                }
            }
            end = open;
        } else if ch.is_ascii_alphanumeric() || b"_$.:!".contains(&ch) {
            if ch != b'!' {
                out.insert(0, char::from(ch));
            }
            end = i;
        } else {
            break;
        }
    }
    out.trim_matches(['.', ':']).to_string()
}
