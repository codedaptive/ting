//! `is_objc_declared_type_ref`: does a reference name the type an Objective-C struct member or alias is declared with?

use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// Whether `r` is the type an Objective-C struct's member or an alias is declared with (fork `isObjcDeclaredTypeRef`,
/// `name-matcher.ts:2746-2748`): an Objective-C `references` edge from a struct, union or type alias. Extraction writes
/// no other `references` from those, and a node id starts with its kind (`kernel/src/ids.rs`).
pub fn is_objc_declared_type_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Objc
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        && ["struct:", "union:", "type_alias:"]
            .iter()
            .any(|kind| r.from_node_id.starts_with(kind))
}
