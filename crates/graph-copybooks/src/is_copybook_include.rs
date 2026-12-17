//! `is_copybook_include`: whether a node is a COBOL copybook include statement.

use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// Whether `node` is a COBOL `COPY X` / `EXEC SQL INCLUDE X` (an `import` node in COBOL), rather than an import in
/// any other language.
pub fn is_copybook_include(node: &Node) -> bool {
    node.kind == NodeKind::Import && node.language == Language::Cobol
}
