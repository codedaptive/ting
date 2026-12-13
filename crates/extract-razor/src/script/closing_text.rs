//! `closing_text`: the fork's `closingText` in `src/extraction/razor-script.ts`.

use ::source_files::js::js_regex;
use regex::bytes::Regex;
use std::sync::LazyLock;

static TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<(/?)text>", ""));

/// The start of the matching `</text>`, counting nested tags whose starts precede `to`.
pub(crate) fn closing_text(s: &[u8], open: usize, to: usize) -> Option<usize> {
    let mut depth = 0;
    for caps in TAG.as_ref()?.captures_iter(&s[open..]) {
        let tag = caps.get(0)?;
        if open + tag.start() >= to {
            break;
        }
        depth += if caps.get(1)?.is_empty() { 1 } else { -1 };
        if depth == 0 {
            return Some(open + tag.start());
        }
    }
    None
}
