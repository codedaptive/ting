//! `split_top_level`: split a bracket group's inside at its top-level commas.

use super::is_closer::is_closer;
use super::is_opener::is_opener;

/// The comma-separated items of `inner`, commas inside nested brackets not splitting.
pub(super) fn split_top_level(inner: &str, angle: bool) -> Vec<&str> {
    let bytes = inner.as_bytes();
    let mut items = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, &c) in bytes.iter().enumerate() {
        if is_opener(c, angle) {
            depth += 1;
        } else if is_closer(c, angle, i.checked_sub(1).map(|p| bytes[p])) {
            depth -= 1;
        } else if c == b',' && depth == 0 {
            items.push(&inner[start..i]);
            start = i + 1;
        }
    }
    items.push(&inner[start..]);
    items
}
