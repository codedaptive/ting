//! `block_roots`: the root each sync block in a hook names.

use crate::hook_markers::{MARKER_BEGIN, MARKER_END, ROOT_PREFIX};

/// The fork's `blockRoots`: for each complete block in `content`, the root it names (`None` for a block that names
/// no root). An unterminated block is not counted.
pub(super) fn block_roots(content: &str) -> Vec<Option<String>> {
    let mut roots = Vec::new();
    let mut current: Option<Option<String>> = None;
    for line in content.split('\n') {
        let trimmed = line.trim();
        if trimmed == MARKER_BEGIN {
            current = Some(None);
            continue;
        }
        let Some(root) = current.as_mut() else {
            continue;
        };
        if let Some(named) = trimmed.strip_prefix(ROOT_PREFIX) {
            *root = Some(named.to_string());
        } else if trimmed == MARKER_END {
            roots.push(current.take().flatten());
        }
    }
    roots
}
