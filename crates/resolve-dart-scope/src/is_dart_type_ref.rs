//! `is_dart_type_ref`: does a Dart reference name a type by a plain name?

use resolve_base_text::is_plain_identifier;
use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;
use shared_model::Node;
use shared_model::NodeKind;

/// The fork's `dartTypeRef` (`name-matcher.ts:14553`): a Dart `references` or inheritance reference by a plain name —
/// a declared type, a supertype, the `Color` of `Color.red` — which is in scope as a bare call is, or through its
/// import prefix.
pub(crate) fn is_dart_type_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Dart
        && (r.reference_kind == ReferenceKind::Edge(EdgeKind::References) || is_inheritance_ref(r))
        && is_plain_identifier(&r.reference_name)
}

/// Fork `VALUE_KINDS` (`name-matcher.ts:32375`).
const VALUE_KINDS: [NodeKind; 4] = [NodeKind::Variable, NodeKind::Constant, NodeKind::Field, NodeKind::Property];

/// Whether `n` is a value a Dart type holds (fork `isDartTypeValue`, `name-matcher.ts:5185-5187`): an enum constant,
/// a `static const` / `final`, owned by a type. A bare name reaches one only from inside the type, like its methods.
pub(crate) fn is_dart_type_value(n: &Node) -> bool {
    n.language == Language::Dart
        && (n.kind == NodeKind::EnumMember || VALUE_KINDS.contains(&n.kind))
        && n.qualified_name.contains("::")
}
