//! `ScriptBlock`: one `<script>` element of a component file, as the fork's `extractScriptBlocks` finds it.

use std::ops::Range;

/// A `<script>` element, as offsets in UTF-16 units into the component file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptBlock {
    /// The opening tag's attributes, from the space after `<script` to before its `>` (empty when it has none).
    pub attrs: Range<usize>,
    /// The text between the opening tag's `>` and `</script` followed by optional whitespace and `>`.
    pub content: Range<usize>,
    /// The 0-based line the content starts on: the line of the opening tag's `>`. The content's leading `\n` is
    /// part of it, so the block's line 1 is this line and `start_line` is the fold's line offset.
    pub start_line: u32,
}
