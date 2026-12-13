//! `vb_unescaped`: a VB.NET name without its escaping brackets.

/// `Name` for an escaped `[Name]`; any other name as it is (fork `unescaped`, vbnet-receivers.ts:1481-1484).
pub fn vb_unescaped(name: &str) -> &str {
    name.strip_prefix('[').and_then(|inner| inner.strip_suffix(']')).unwrap_or(name)
}
