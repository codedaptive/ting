//! `is_pascal_parenless_ref`: whether a reference is a parenless Pascal name.

use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

use crate::parse_parenless::parse_parenless;

/// Whether `r` is a Pascal `references` reference named `{mode[=target][@Class]}.Path` (see `parse_parenless`),
/// which only `match_parenless_ref` resolves (the fork's `isPascalParenlessRef`, pascal-scope.ts:77-79).
pub fn is_pascal_parenless_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Pascal
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        && parse_parenless(&r.reference_name).is_some()
}
