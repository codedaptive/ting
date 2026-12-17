//! `param_part`: one piece of a parameter's type or default (4fdda779 name-matcher.ts:14027-14036: PARAM_ANGLE and
//! PARAM_PART; the other groups are `group_end.rs`).
//!
//! Each of these patterns has one parse from a given start: every alternative starts with a character of its own
//! (the fork's comment at :14028-14034 says so for PART), a group ends at its first closer, and `=` before `>` is
//! always `=>`. So each is a scan that answers the one end, `None` where the pattern fails. Offsets are bytes; a char
//! past ASCII is stepped over a byte at a time, which every class here treats alike.

use crate::group_end::group_end;
use shared_text::is_js_whitespace as is_js_space;

fn js_space_at(t: &str, p: usize) -> bool {
    t.get(p..)
        .and_then(|rest| rest.chars().next())
        .is_some_and(is_js_space)
}

/// `=>|=(?!>)`: an `=` at `k` is `=>` when a `>` follows.
fn equals_end(t: &[u8], k: usize) -> usize {
    if t.get(k + 1) == Some(&b'>') {
        k + 2
    } else {
        k + 1
    }
}

/// `<(?!\s)(?:=>|=(?!>)|[^<>=]|<(?:=>|=(?!>)|[^<>=])*>)*>`: the end past the type arguments opened at `p`.
fn angle_end(text: &str, p: usize) -> Option<usize> {
    if js_space_at(text, p + 1) {
        return None;
    }
    let t = text.as_bytes();
    let mut k = p + 1;
    loop {
        match *t.get(k)? {
            b'=' => k = equals_end(t, k),
            b'>' => return Some(k + 1),
            b'<' => {
                k += 1;
                loop {
                    match *t.get(k)? {
                        b'=' => k = equals_end(t, k),
                        b'>' => break,
                        b'<' => return None,
                        _ => k += 1,
                    }
                }
                k += 1;
            }
            _ => k += 1,
        }
    }
}

/// PARAM_PART at `p`: `=>`, `=`, any char but `,(){}[]<>=`, a `<` before a blank, a `>` before a blank or `=`, or a
/// balanced group. `None` where none starts.
pub(crate) fn param_part(text: &str, p: usize) -> Option<usize> {
    let t = text.as_bytes();
    match *t.get(p)? {
        b'=' => Some(equals_end(t, p)),
        b'<' if js_space_at(text, p + 1) => Some(p + 1),
        b'<' => angle_end(text, p),
        b'>' if js_space_at(text, p + 1) || t.get(p + 1) == Some(&b'=') => Some(p + 1),
        b'(' => group_end(t, p, b'(', b')'),
        b'{' => group_end(t, p, b'{', b'}'),
        b'[' => group_end(t, p, b'[', b']'),
        b',' | b')' | b'}' | b']' | b'>' => None,
        _ => Some(p + 1),
    }
}
