//! `ScriptFold`: the fork's `ScriptFold` (`src/extraction/sfc-script.ts`), how one script block joins its component.

use ::shared_model::Language;

/// Where a script block's extraction goes in its component file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptFold {
    /// The component file's path; the block's own file node is `file:<path>` too.
    pub file_path: String,
    /// The component node that holds what the block holds at its top level.
    pub component_id: String,
    /// Lines before the block in the component file: the block's line 1 is `line_offset + 1`.
    pub line_offset: u32,
    /// The component file's language, which every folded node and reference takes.
    pub language: Language,
    /// The block runs once per component instance (Vue `<script setup>`, a Svelte instance script, Astro's
    /// frontmatter and scripts), so its top-level calls and references are the component's.
    pub per_instance: bool,
}
