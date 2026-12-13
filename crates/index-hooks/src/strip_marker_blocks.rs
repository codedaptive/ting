//! `strip_marker_blocks`: a hook's content without the project's own sync blocks.

use crate::block_owner::BlockOwner;
use crate::hook_markers::{MARKER_BEGIN, MARKER_END, ROOT_PREFIX};

/// The fork's `stripMarkerBlocks`: removes the blocks `owner` claims (and the blank line after each), leaving every
/// other project's block and all user content in place. A block with no end marker runs to the end of the file.
pub(super) fn strip_marker_blocks(content: &str, owner: &BlockOwner<'_>) -> String {
    let lines: Vec<&str> = content.split('\n').collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim() != MARKER_BEGIN {
            kept.push(lines[i]);
            i += 1;
            continue;
        }
        let mut end = i;
        while end < lines.len() && lines[end].trim() != MARKER_END {
            end += 1;
        }
        let block = &lines[i..(end + 1).min(lines.len())];
        let block_root = block.iter().find_map(|l| l.trim().strip_prefix(ROOT_PREFIX));
        if owner.owns(block_root) {
            if lines.get(end + 1).is_some_and(|l| l.trim().is_empty()) {
                end += 1;
            }
        } else {
            kept.extend_from_slice(block);
        }
        i = end + 1;
    }
    kept.join("\n")
}
