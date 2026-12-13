//! `simple_binding`: the name a pattern that is a name alone binds.

use std::sync::OnceLock;

use regex::Regex;

fn with_ref() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\s*(?:ref\s+)?(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*$").expect("literal regex")
    })
}

fn without_ref() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*$").expect("literal regex"))
}

/// The name, and its offset in `text`, when `text` is a pattern of a name alone: `x`, `mut x`, and with `allow_ref`
/// also `ref x` / `ref mut x` (a parameter's pattern takes no `ref`). The fork's `simple` / `short` patterns.
pub fn simple_binding(text: &str, allow_ref: bool) -> Option<(&str, usize)> {
    let re = if allow_ref { with_ref() } else { without_ref() };
    let name = re.captures(text)?.get(1)?;
    Some((name.as_str(), name.start()))
}
