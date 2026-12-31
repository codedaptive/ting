//! Puts one root's answer in a root-free, run-free form, so answers from two roots compare.
use super::super::super::normalise_text::normalise_text;

/// `text` through the one normaliser (`normalise_text`) with `root` as the literal for `<root>`: the root's spelling
/// and every value that changes from run to run (each node's `updatedAt` stamp among them) become fixed tokens. A
/// trailing '/' on `root` is dropped first, so a path under the root reads `<root>/x` whether or not the given root
/// ends in '/', and the root itself reads `<root>`.
pub fn normalise_answer(text: &str, root: &str) -> String {
    normalise_text(text, &[(root.trim_end_matches('/').to_string(), "<root>".to_string())])
}
