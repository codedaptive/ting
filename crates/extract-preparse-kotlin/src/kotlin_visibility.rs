//! A declaration's visibility from its `modifiers` text (kotlin.ts:5-18 at 4fdda779, kotlinVisibility).

use ::shared_model::Visibility;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// The first `modifiers` child whose text names a visibility decides, testing `public` before the others as the fork does; public by default.
pub(super) fn kotlin_visibility(node: Node, source: &WalkSource<'_>) -> Visibility {
    for child in node.children(&mut node.walk()) {
        if child.kind() != "modifiers" {
            continue;
        }
        let text = source.node_text(child);
        for (word, visibility) in [
            ("public", Visibility::Public),
            ("private", Visibility::Private),
            ("protected", Visibility::Protected),
            ("internal", Visibility::Internal),
        ] {
            if text.contains(word) {
                return visibility;
            }
        }
    }
    Visibility::Public
}
