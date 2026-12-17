//! Python text split at its top-level commas.

use resolve_base_python_text::python_bracket_depth;

/// `text` split at its commas outside any bracket (fork `pythonTopLevelParts`, name-matcher.ts:895-910); a closing
/// bracket never takes the depth below zero. Always at least one part.
pub fn python_top_level_parts(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut from) = (0, 0);
    for (i, c) in text.char_indices() {
        depth = python_bracket_depth(c, depth);
        if c == ',' && depth == 0 {
            parts.push(&text[from..i]);
            from = i + 1;
        }
    }
    parts.push(&text[from..]);
    parts
}
