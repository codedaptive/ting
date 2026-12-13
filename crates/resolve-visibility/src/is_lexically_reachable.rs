//! `is_lexically_reachable`: can a reference reach a declaration by its scope?

use crate::lexical_scope_of::lexical_scope_of;
use crate::local_declaration_scope::local_declaration_scope;
use resolve_base_text::is_plain_identifier;
use resolve_literal_holder::{HOST_GLOBAL_PREFIXES, is_object_literal_owner, is_object_member_reachable_by_name, is_path_holder};
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Types a function body can declare for itself (fork `LOCAL_TYPE_KINDS`).
fn is_local_type_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Enum
            | NodeKind::Interface
            | NodeKind::Trait
            | NodeKind::TypeAlias
    )
}

/// Whether a path holder hangs on the global object: its qualified name's last `::` segment starts with one of
/// `HOST_GLOBAL_PREFIXES` (fork `HOST_GLOBAL_PREFIX` read at name-matcher.ts:1772), so `window.App = {…}` is the
/// global `App`.
fn is_hung_on_global(candidate: &Node) -> bool {
    candidate
        .qualified_name
        .rsplit("::")
        .next()
        .is_some_and(|last| HOST_GLOBAL_PREFIXES.iter().any(|prefix| last.starts_with(prefix)))
}

/// Whether the reference is where the candidate's scope lets it be named (fork `isLexicallyReachable`): a JS object
/// literal's member function never by a plain name, except the ways `is_object_member_reachable_by_name` allows, and an
/// object literal hung on a path other than the global object's (`App.utils = {…}`) never by a plain name at all
/// (fork name-matcher.ts:1763-1774); a variable or constant local to a function body (`local_declaration_scope`) only
/// from inside that body; a function, method or type declared inside a function (`lexical_scope_of`) only from inside
/// it, so `join(…)` in one function never binds a `join` another function nests. Everything else, and anything C or
/// C++ (whose nesting is an artifact), is reachable.
pub fn is_lexically_reachable(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let within = |(start, end): (u32, u32)| {
        r.file_path == candidate.file_path && r.line >= start && r.line <= end
    };
    let plain = is_plain_identifier(&r.reference_name);
    if candidate.kind == NodeKind::Function && plain && !is_object_member_reachable_by_name(candidate, r, ctx) {
        return false;
    }
    if plain && is_path_holder(candidate) && is_object_literal_owner(candidate) && !is_hung_on_global(candidate) {
        return false;
    }
    let scala_field = candidate.kind == NodeKind::Field && candidate.language == Language::Scala;
    if matches!(candidate.kind, NodeKind::Variable | NodeKind::Constant) || scala_field {
        return local_declaration_scope(candidate, ctx).is_none_or(within);
    }
    if !matches!(candidate.kind, NodeKind::Function | NodeKind::Method)
        && !is_local_type_kind(candidate.kind)
    {
        return true;
    }
    if matches!(candidate.language, Language::C | Language::Cpp) {
        return true;
    }
    lexical_scope_of(candidate, ctx).is_none_or(within)
}
