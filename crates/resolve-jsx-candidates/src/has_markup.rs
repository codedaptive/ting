//! `has_markup`: the fork's JSX-file gate (4fdda779 callback-synthesizer.ts:2609, 5322).

/// Whether `text` holds a closing tag or a self-closing one (`</`, `/>`): the cheap test every JSX reader runs
/// before reading tags.
pub fn has_markup(text: &str) -> bool {
    text.contains("</") || text.contains("/>")
}
