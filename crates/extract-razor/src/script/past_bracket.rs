//! `past_bracket`: the fork's `pastBracket` in `src/extraction/razor-script.ts`.

use super::skip_csharp_string::skip_csharp_string;

/// Return the offset past the matching bracket, ignoring brackets in strings and comments,
/// or `None` for an invalid opener, an unclosed bracket, or an unclosed block comment.
pub(crate) fn past_bracket(s: &[u8], open: usize) -> Option<usize> {
    let mut stack = vec![closer(*s.get(open)?)?];
    let mut i = open + 1;
    while i < s.len() {
        match s[i] {
            b'"' | b'\'' => i = skip_csharp_string(s, i) - 1,
            b'/' if s.get(i + 1) == Some(&b'/') => {
                while i < s.len() && s[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if s.get(i + 1) == Some(&b'*') => {
                i = i + 2 + s[i + 2..].windows(2).position(|w| w == b"*/")? + 1;
            }
            c => {
                if let Some(close) = closer(c) {
                    stack.push(close);
                } else if stack.last() == Some(&c) {
                    stack.pop();
                    if stack.is_empty() {
                        return Some(i + 1);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn closer(c: u8) -> Option<u8> {
    match c {
        b'(' => Some(b')'),
        b'[' => Some(b']'),
        b'{' => Some(b'}'),
        _ => None,
    }
}
