//! `find_frontmatter`: the fork's `AstroExtractor.extractFrontmatter`.

use ::source_files::js::js_trim;
use ::source_files::js::line_ranges;
use super::Frontmatter;

/// The frontmatter of the Astro file whose `js_view` is `view`: the first line that is not blank (after
/// JavaScript's `trim`) must be `---`, and the content runs to the next line that trims to `---`. No opening
/// fence, or one never closed, is no frontmatter (rather than the whole template read as TypeScript).
pub(crate) fn find_frontmatter(view: &[u8]) -> Option<Frontmatter> {
    let lines = line_ranges(view);
    let trimmed = |i: usize| js_trim(&view[lines[i].0..lines[i].1]);
    let open = (0..lines.len()).find(|&i| !trimmed(i).is_empty())?;
    if trimmed(open) != b"---" {
        return None;
    }
    let close = (open + 1..lines.len()).find(|&i| trimmed(i) == b"---")?;
    let start = lines[open + 1].0;
    let end = if close > open + 1 { lines[close - 1].1 } else { start };
    Some(Frontmatter {
        content: start..end,
        start_line: u32::try_from(open + 1).unwrap_or(u32::MAX),
        end_line: u32::try_from(close).unwrap_or(u32::MAX),
    })
}
