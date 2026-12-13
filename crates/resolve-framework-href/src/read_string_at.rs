//! A string or template literal read as text (fork frameworks/expo-router.ts:235-282).

use crate::hole::HOLE;
use crate::skip_template::skip_template;

/// The literal (`'…'`, `"…"` or a template) starting at byte `at`, unescaped, with every `${…}` replaced by
/// [`HOLE`]. `None` when `at` is not on a char boundary or not at a quote, and when a quoted string never closes; an
/// unclosed template runs to the end of `s` (:255-279).
pub fn read_string_at(s: &str, at: usize) -> Option<String> {
    let mut chars = s.get(at..)?.chars();
    match chars.next()? {
        q @ ('"' | '\'') => {
            let mut out = String::new();
            while let Some(ch) = chars.next() {
                match ch {
                    '\\' => out.extend(chars.next()),
                    c if c == q => return Some(out),
                    c => out.push(c),
                }
            }
            None
        }
        '`' => Some(template_text(&s[at + 1..skip_template(s, at)])),
        _ => None,
    }
}

/// A template body as text: escapes unescaped, each `${…}` (braces counted, :265-275) one [`HOLE`].
fn template_text(body: &str) -> String {
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => out.extend(chars.next()),
            '$' if chars.peek() == Some(&'{') => {
                let mut depth = 0;
                for c in chars.by_ref() {
                    if c == '{' {
                        depth += 1;
                    } else if c == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                }
                out.push_str(HOLE);
            }
            c => out.push(c),
        }
    }
    out
}
