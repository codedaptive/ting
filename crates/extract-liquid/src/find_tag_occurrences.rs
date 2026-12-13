//! `find_tag_occurrences`: the fork's `LiquidExtractor.findTagOccurrences`.

use ::source_files::js::js_regex;
use super::{liquid_block_tags, silent_region_at, TagOccurrence, LIQUID_TAGS};

/// Every occurrence in `view` of a tag named by `tag_pattern` whose arguments match `arg_pattern` (both JavaScript
/// regex source, as the fork passes them), in both spellings, sorted by offset (a stable sort, braced tags first on a
/// tie): a braced tag (`{% render 'card' %}`), matched from the tag's start by `^\{%[-]?\s*(tag)\s+arg`, and a bare
/// line inside a `{% liquid %}` tag's body (`liquid_block_tags`). Complete tags are consumed one at a time
/// (`LIQUID_TAGS`), so a quoted string or an inline `#` comment cannot start a second match inside a tag, and a tag
/// starting in a silent region (`silent_regions`) skips the scan to that region's end.
pub(crate) fn find_tag_occurrences(
    view: &[u8],
    silent: &[(usize, usize)],
    tag_pattern: &str,
    arg_pattern: &str,
) -> Vec<TagOccurrence> {
    let braced = js_regex(&format!(r"^\{{%[-]?\s*({tag_pattern})\s+{arg_pattern}"), "");
    let (Some(tags), Some(braced)) = (LIQUID_TAGS.as_ref(), braced) else { return Vec::new() };
    let mut found = Vec::new();
    let mut blocks = Vec::new();
    let mut at = 0;
    while let Some(tag) = tags.captures_at(view, at) {
        let (Some(whole), Some(name)) = (tag.get(0), tag.get(1)) else { break };
        if let Some((_, end)) = silent_region_at(silent, whole.start()) {
            at = end;
            continue;
        }
        at = whole.end();
        if name.as_bytes() == b"liquid" {
            if let Some(body) = tag.get(2) {
                blocks.push((body.start(), body.end()));
            }
            continue;
        }
        if let Some(m) = braced.captures(&view[whole.range()]) {
            let groups = m.iter().skip(1).map(|g| g.map(|g| (whole.start() + g.start(), whole.start() + g.end())));
            let len = m.get(0).map_or(0, |g| g.len());
            found.push(TagOccurrence { index: whole.start(), len, groups: groups.collect(), text_end: whole.end() });
        }
    }
    for (start, end) in blocks {
        found.extend(liquid_block_tags(view, start, end, tag_pattern, arg_pattern));
    }
    found.sort_by_key(|o| o.index);
    found
}
