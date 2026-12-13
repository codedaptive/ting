//! `last_segment`: a type reference's last path segment (fork orphans.ts `lastSegment`).

use regex::Regex;
use std::sync::LazyLock;

/// The path separators a type reference is split on: `::`, `.` and `/`, leftmost first.
static SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"::|\.|/").unwrap_or_else(|err| panic!("invalid separator pattern: {err}")));

/// A type's last path segment with generic arguments dropped and whitespace trimmed: `std::fmt::Display` is
/// `Display`, `From<T>` is `From`.
pub fn last_segment(reference: &str) -> String {
    let bare = reference.split('<').next().unwrap_or(reference).trim();
    SEPARATOR.split(bare).last().unwrap_or(bare).to_string()
}
