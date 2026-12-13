//! `liquid_block_tags`: the second half of the fork's `findTagOccurrences`, the bare tags of a `{% liquid %}` body.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::line_ranges;
use super::TagOccurrence;

/// `/^[ \t]*(\w+)/`: the first word of a body line, which opens or closes a silent block.
static FIRST_WORD: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^[ \t]*(\w+)", ""));

/// The tags named by `tag_pattern` with arguments matching `arg_pattern` written bare, one per line, in the
/// `{% liquid %}` body at `[body_start, body_end)` of `view`. Each line (split at `\n`) is matched from its start by
/// `^[ \t]*(tag)[ \t]+arg`, so prose, filters and inline `#` comments do not match; the occurrence starts after the
/// line's leading spaces and tabs. Lines from a `comment` or `raw` line through its `endcomment` or `endraw` line
/// are skipped, the opening and closing lines included.
pub(crate) fn liquid_block_tags(
    view: &[u8],
    body_start: usize,
    body_end: usize,
    tag_pattern: &str,
    arg_pattern: &str,
) -> Vec<TagOccurrence> {
    let bare = js_regex(&format!(r"^[ \t]*({tag_pattern})[ \t]+{arg_pattern}"), "");
    let (Some(first_word), Some(bare)) = (FIRST_WORD.as_ref(), bare) else { return Vec::new() };
    let mut found = Vec::new();
    let mut suppressed: Option<&[u8]> = None;
    for (start, end) in line_ranges(&view[body_start..body_end]) {
        let (start, end) = (body_start + start, body_start + end);
        let line = &view[start..end];
        let name = first_word.captures(line).and_then(|c| c.get(1)).map(|m| m.as_bytes());
        if let Some(open) = suppressed {
            if name.and_then(|n| n.strip_prefix(b"end")) == Some(open) {
                suppressed = None;
            }
        } else if name == Some(b"comment") || name == Some(b"raw") {
            suppressed = name;
        } else if let Some(m) = bare.captures(line) {
            let full = m.get(0).map_or(0, |g| g.len());
            let lead = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
            let groups = m.iter().skip(1).map(|g| g.map(|g| (start + g.start(), start + g.end())));
            let (index, len) = (start + lead, full - lead);
            found.push(TagOccurrence { index, len, groups: groups.collect(), text_end: end });
        }
    }
    found
}
