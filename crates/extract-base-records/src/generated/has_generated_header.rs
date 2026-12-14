//! `has_generated_header`: whether a file's head carries a machine-generation banner.

use super::block_delims::BLOCK_DELIMS;
use super::comment_leader::COMMENT_LEADER;
use super::generated_content_patterns::GENERATED_CONTENT_PATTERNS;
use super::generated_stem::GENERATED_STEM;
use ::shared_text::utf16_prefix;

/// How much of a file is its header: room for a build-tag block and a license preamble above the banner, tight
/// enough that a banner held as a string constant in a generator's own body is not read as one.
const HEADER_SCAN_CHARS: usize = 8192;
const HEADER_SCAN_LINES: usize = 60;

/// The fork's `hasGeneratedHeader`. Reads the first 8192 UTF-16 units and at most 60 lines of them; a marker counts
/// only on a comment line or inside an open block comment. The block state advances after a line is tested, so the
/// opening line of a block banner is matched by its leader. Called once per file at index time; the answer is stored
/// on the file record.
pub fn has_generated_header(content: &str) -> bool {
    if content.is_empty() {
        return false;
    }
    let head = utf16_prefix(content, HEADER_SCAN_CHARS);
    if !GENERATED_STEM.as_ref().is_some_and(|re| re.is_match(head)) {
        return false;
    }
    let mut open_block: Option<(&str, &str)> = None;
    for line in head.split('\n').take(HEADER_SCAN_LINES) {
        let comment_line = COMMENT_LEADER.as_ref().is_some_and(|re| re.is_match(line));
        if (open_block.is_some() || comment_line)
            && GENERATED_CONTENT_PATTERNS
                .iter()
                .flatten()
                .any(|pattern| pattern.is_match(line))
        {
            return true;
        }
        if let Some((_, close)) = open_block {
            if line.contains(close) {
                open_block = None;
            }
            continue;
        }
        for (open, close) in BLOCK_DELIMS {
            let Some(at) = line.find(open) else {
                continue;
            };
            // A same-line close leaves no open block.
            if !line[at + open.len()..].contains(close) {
                open_block = Some((open, close));
            }
            break;
        }
    }
    false
}
