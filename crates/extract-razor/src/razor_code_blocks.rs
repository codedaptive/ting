//! `razor_code_blocks`: the fork's `RazorExtractor.extractCodeBlocks`.

use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::line_number;
use ::source_files::js::line_starts;
use super::match_brace;

/// `@code {`, `@functions {` (Blazor) and `@{` (Razor).
static BLOCK_START: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"@(?:code|functions)\b\s*\{|@\{", ""));

/// The C# blocks of the Razor file whose `js_view` is `view`, in order: each block's content (between its braces,
/// matched by `match_brace`) and the 0-based line its first unit is on. A block that never closes is skipped and
/// the search goes on past its opening; after a block it goes on from its closing brace, so a block inside a
/// block is not found twice.
pub(crate) fn razor_code_blocks(view: &[u8]) -> Vec<(Range<usize>, u32)> {
    let Some(re) = BLOCK_START.as_ref() else { return Vec::new() };
    let starts = line_starts(view);
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(m) = re.find_at(view, at) {
        at = m.end();
        let Some(open) = view[m.start()..].iter().position(|&b| b == b'{').map(|i| m.start() + i) else { continue };
        let Some(close) = match_brace(view, open) else { continue };
        // The newlines up to and including the `{`: the line the content starts on.
        out.push((open + 1..close, line_number(&starts, open + 1) - 1));
        at = close;
    }
    out
}
