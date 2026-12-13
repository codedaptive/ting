//! `is_plain_dart_call`: is a Dart reference a call by a plain name?

use resolve_base_text::is_plain_identifier;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// The name test of the fork's `dartBare` (`name-matcher.ts:14551`): a Dart call by a plain name
/// (`is_plain_identifier`). The call is bare when its line also shows no receiver (`is_receiver_less_dart_call`),
/// which is read only when needed.
pub(crate) fn is_plain_dart_call(r: &UnresolvedRef) -> bool {
    r.language == Language::Dart
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && is_plain_identifier(&r.reference_name)
}
