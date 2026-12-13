//! `parse_rust_impl_header`: read an `impl Trait for Type` header.

use std::sync::OnceLock;

use regex::Regex;

use crate::rust_impl_header::RustImplHeader;

fn re(i: usize) -> &'static Regex {
    static RES: OnceLock<[Regex; 4]> = OnceLock::new();
    &RES.get_or_init(|| {
        [
            r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?impl\b",
            r"^(?:&\s*(?:'[A-Za-z0-9_]+\s+)?(?:mut\s+)?|dyn\s+)+",
            r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:<|$)",
            r"^\s*(?:const\s+)?([A-Za-z_][A-Za-z0-9_]*)",
        ]
        .map(|p| Regex::new(p).expect("literal regex"))
    })[i]
}

/// `text` up to its first `{` and its `where`, trimmed.
fn before_body(text: &str) -> &str {
    let t = text.split('{').next().unwrap_or(text);
    // Byte matching is safe inside Unicode comments; an ASCII match establishes a UTF-8 boundary for the cut.
    let cut = (0..t.len()).find(|&i| t.as_bytes()[i..].starts_with(b"where") && is_word_edge(t, i, 5));
    cut.map_or(t, |i| &t[..i]).trim()
}

fn is_word_edge(t: &str, i: usize, len: usize) -> bool {
    let w = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let b = t.as_bytes();
    (i == 0 || !w(b[i - 1])) && b.get(i + len).is_none_or(|&c| !w(c))
}

/// The first identifier followed by `<` or the end, past any `&`, `&'a`, `mut` or `dyn` (the fork's `head`).
fn head(part: &str) -> String {
    let p = re(1).replace(part.trim(), "");
    re(2).captures(p.trim()).and_then(|c| c.get(1)).map_or(String::new(), |m| m.as_str().to_string())
}

/// The identifiers inside the first `<` of `part`, no lifetimes, `mut` or `dyn` (the fork's `args`).
fn args(part: &str) -> Vec<String> {
    let Some(open) = part.find('<') else {
        return Vec::new();
    };
    let b = &part.as_bytes()[open + 1..];
    let w = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let prev_ok = i == 0 || !(w(b[i - 1]) || b[i - 1] == b'\'');
        if (b[i].is_ascii_alphabetic() || b[i] == b'_') && prev_ok {
            let e = (i..b.len()).find(|&j| !w(b[j])).unwrap_or(b.len());
            let id = String::from_utf8_lossy(&b[i..e]).into_owned();
            if id != "mut" && id != "dyn" {
                out.push(id);
            }
            i = e;
        } else {
            i += 1;
        }
    }
    out
}

/// The impl's own generics (`<'a, T: Into<U>>`) as their texts, and the rest of the header after them.
fn split_params(rest: &str) -> (Vec<String>, &str) {
    if !rest.starts_with('<') {
        return (Vec::new(), rest);
    }
    let b = rest.as_bytes();
    let (mut depth, mut from, mut params) = (0, 1, Vec::new());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'<' => depth += 1,
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            b',' if depth == 1 => {
                params.push(rest[from..i].to_string());
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    params.push(rest[from..i.min(rest.len())].to_string());
    (params, rest.get(i + 1..).unwrap_or_default().trim())
}

/// `impl<'a, T> From<&'a Handle> for NonNull<Entry> where … {` → its trait and type (the fork's `parseRustImplHeader`);
/// `None` for an inherent impl (no ` for ` outside angle brackets).
pub fn parse_rust_impl_header(text: &str) -> Option<RustImplHeader> {
    let stripped = re(0).replace(text, "");
    let (params, rest) = split_params(before_body(&stripped));
    let b = rest.as_bytes();
    let mut depth = 0i32;
    let split = (0..b.len()).find(|&i| {
        match b[i] {
            b'<' => depth += 1,
            b'>' => depth -= 1,
            _ => {}
        }
        depth == 0 && b[i].is_ascii_whitespace() && rest[i + 1..].starts_with("for") && rest[i + 4..].starts_with(char::is_whitespace)
    })?;
    let trait_part = rest[..split].trim();
    let trait_part = trait_part.strip_prefix('!').unwrap_or(trait_part);
    let self_part = rest.get(split + 5..).unwrap_or_default();
    let self_bare = re(1).replace(self_part.trim(), "").into_owned();
    Some(RustImplHeader {
        trait_name: head(trait_part.split('<').next().unwrap_or(trait_part)),
        trait_args: args(trait_part),
        self_ty: head(self_part),
        self_args: args(&self_bare),
        self_text: before_body(self_part).to_string(),
        params: params.iter().filter_map(|p| Some(re(3).captures(p)?.get(1)?.as_str().to_string())).collect(),
    })
}
