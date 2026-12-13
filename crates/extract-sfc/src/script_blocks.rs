//! `script_blocks`: the fork's `SFC_SCRIPT_ELEMENT` scan in `src/extraction/sfc-script.ts` (4fdda779).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::line_number;
use ::source_files::js::line_starts;
use super::ScriptBlock;

static SCRIPT: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"<script(\s[^>]*?)?(?:/>|>([\s\S]*?)</script\s*>)", ""));

/// Every script block of the component file whose `js_view` is `view`, in order. A self-closing `<script />`
/// matches on its own and is skipped because it has no content group. A body's content runs to the first
/// `</script` followed by optional whitespace and `>`; tag names are case-sensitive.
pub fn script_blocks(view: &[u8]) -> Vec<ScriptBlock> {
    let Some(re) = SCRIPT.as_ref() else { return Vec::new() };
    let starts = line_starts(view);
    re.captures_iter(view)
        .filter_map(|caps| {
            let content = caps.get(2)?;
            let attrs = caps.get(1).map_or(content.start() - 1..content.start() - 1, |m| m.range());
            // The line of the opening tag's `>`: the newlines before the content.
            let start_line = line_number(&starts, content.start()) - 1;
            Some(ScriptBlock { attrs, content: content.range(), start_line })
        })
        .collect()
}
