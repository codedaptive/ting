//! `is_dart_library_decl`: is a node declared at the top level of a Dart library?

use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// What a Dart library declares at its top level (fork `DART_LIBRARY_DECL_KINDS`, `name-matcher.ts:5190`): a
/// function, a type, a typedef, a top-level `final` / `const`. The fork's `mixin` and `extension` are no node kinds
/// here: the extractor gives them the kind `class`.
const DART_LIBRARY_DECL_KINDS: [NodeKind; 9] = [
    NodeKind::Function,
    NodeKind::Class,
    NodeKind::Enum,
    NodeKind::TypeAlias,
    NodeKind::Constant,
    NodeKind::Variable,
    NodeKind::Interface,
    NodeKind::Struct,
    NodeKind::Trait,
];

/// Whether `n` is a Dart declaration of one of those kinds owned by nothing (fork `isDartLibraryDecl`,
/// `name-matcher.ts:5192-5194`).
pub fn is_dart_library_decl(n: &Node) -> bool {
    n.language == Language::Dart && DART_LIBRARY_DECL_KINDS.contains(&n.kind) && !n.qualified_name.contains("::")
}
