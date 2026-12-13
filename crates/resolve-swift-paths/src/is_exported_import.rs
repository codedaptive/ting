//! `is_exported_import`: is a Swift import node an `@_exported import`?

use shared_model::Node;

/// Whether this import node is an `@_exported import`. Its signature is the whole import statement as extraction stored
/// it (attributes included), so the attribute is a whitespace-separated token before the `import` keyword.
pub fn is_exported_import(node: &Node) -> bool {
    let signature = node.signature.as_deref().unwrap_or("");
    let tokens: Vec<&str> = signature.split_whitespace().collect();
    tokens
        .iter()
        .position(|t| *t == "import")
        .is_some_and(|at| at > 0 && tokens[..at].contains(&"@_exported"))
}
