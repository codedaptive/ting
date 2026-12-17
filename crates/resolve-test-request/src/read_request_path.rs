//! `read_request_path`: the path a test request's argument spells (fork 4fdda779, tier-synthesizer.ts:956-1041).

use std::sync::OnceLock;
use regex::Regex;
use resolve_framework_object_literal::skip_js_space;
use ::shared_model::Language;
use operand::{is_decimal_point, close_brace, operand_end};

/// The string a request's path argument builds, starting at byte `i` of `s`: literals verbatim, each computed piece
/// (a concatenated operand, an interpolation, a Spring `{var}` template) as one `HOLE`. `None` unless it starts with
/// a literal: `route('songs.index')` or `$url` names no path this pass can read. PHP concatenates with `.`, Java and
/// Kotlin with `+`; Kotlin and PHP double-quoted strings interpolate (4fdda779 :956-1011).
pub(crate) fn read_request_path(s: &str, mut i: usize, lang: Language) -> Option<String> {
    let b = s.as_bytes();
    let concat = if lang == Language::Php { b'.' } else { b'+' };
    let mut out = Vec::new();
    let mut literal = false;
    loop {
        i = skip_js_space(s, i);
        match b.get(i) {
            Some(&(b'"' | b'\'')) => {
                i = read_literal(b, i, lang, &mut out)?;
                literal = true;
            }
            _ => {
                if !literal {
                    return None;
                }
                let end = operand_end(b, i, concat);
                if end == i {
                    break;
                }
                out.extend_from_slice(HOLE.to_string().as_bytes());
                i = end;
            }
        }
        i = skip_js_space(s, i);
        if b.get(i) == Some(&concat) && !is_decimal_point(b, i, concat) {
            i += 1;
            continue;
        }
        break;
    }
    // The bytes are the source's own, in order, with whole characters skipped or HOLEs put in, so they are UTF-8.
    let out = String::from_utf8_lossy(&out).into_owned();
    Some(if lang == Language::Php {
        out
    } else {
        // Spring's URI templates: `get("/owners/{ownerId}", id)`.
        spring_template()
            .replace_all(&out, HOLE.to_string())
            .into_owned()
    })
}

fn spring_template() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{[^{}/]*\}").expect("literal regex"))
}

/// Reads the quoted literal whose quote is at `open` into `out`; the index just past its closing quote, `None` when
/// it never closes (4fdda779 :969-995).
fn read_literal(b: &[u8], open: usize, lang: Language, out: &mut Vec<u8>) -> Option<usize> {
    let quote = b[open];
    let interpolates = quote == b'"' && lang != Language::Java;
    let word = |at: usize| {
        b.get(at)
            .is_some_and(|&c| c.is_ascii_alphanumeric() || c == b'_')
    };
    let mut i = open + 1;
    while i < b.len() && b[i] != quote {
        let c = b[i];
        if c == b'\\' {
            i += 1;
            out.extend(b.get(i));
        } else if interpolates && c == b'$' && (b.get(i + 1) == Some(&b'{') || word(i + 1)) {
            // `${expr}`, `$name`, PHP's `$user->id`
            if b[i + 1] == b'{' {
                i = close_brace(b, i + 1);
            } else {
                while word(i + 1) {
                    i += 1;
                }
                while lang == Language::Php && b[i + 1..].starts_with(b"->") && word(i + 3) {
                    i += 2;
                    while word(i + 1) {
                        i += 1;
                    }
                }
            }
            out.extend_from_slice(HOLE.to_string().as_bytes());
        } else if interpolates && lang == Language::Php && c == b'{' && b.get(i + 1) == Some(&b'$')
        {
            i = close_brace(b, i);
            out.extend_from_slice(HOLE.to_string().as_bytes());
        } else {
            out.push(c);
        }
        i += 1;
    }
    (i < b.len()).then_some(i + 1)
}

mod operand;

/// A test URL as route segments, holes as `*`, and as the edge's `href` shows it, holes as `${…}`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RequestPath {
    /// The non-empty `/`-separated segments; a segment holding a HOLE is `*`.
    pub(crate) segs: Vec<String>,
    /// `/` and the segments, `*` shown as `${…}`.
    pub(crate) display: String,
}

/// One computed piece of a path (a concatenated operand, an interpolation, a Spring `{var}`): a character no URL
/// literal holds, so a segment containing it is a parameter and nothing else (4fdda779 expo-router.ts:170).
pub(crate) const HOLE: char = '\u{0}';
