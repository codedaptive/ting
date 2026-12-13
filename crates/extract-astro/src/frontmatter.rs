//! `Frontmatter`: an Astro component's `---` fenced script, as the fork's `AstroExtractor.extractFrontmatter`
//! returns it.

use std::ops::Range;

/// The frontmatter of an Astro file, as offsets in UTF-16 units and 0-based lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Frontmatter {
    /// The lines between the fences, joined by their `\n`s (empty when the fences are adjacent).
    pub(crate) content: Range<usize>,
    /// The line after the opening fence, where the content starts.
    pub(crate) start_line: u32,
    /// The line of the closing fence.
    pub(crate) end_line: u32,
}
