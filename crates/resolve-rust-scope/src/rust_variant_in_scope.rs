//! `rust_variant_in_scope`: can a bare name mean this enum variant?

use resolve_rust_items::rust_use_items_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::ReferenceKind;

/// Whether the bare name `r` can mean the enum variant `candidate` (the variant half of the fork's
/// `isRustNameInScope`): only through a `use` of it or of its enum's `*`, and never where a type is named (ripgrep's
/// every `Some(x)` bound to its `EncodingMode::Some` variant). A `use` of the variant itself names that enum's: `use
/// crate::models::E::Good` is `models`'s `E::Good`, not an `E::Good` another module declares.
pub(crate) fn rust_variant_in_scope(candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::References) {
        return false;
    }
    let name = r.reference_name.as_str();
    let uses = rust_uses_of(&r.file_path, cx);
    let owner = candidate.qualified_name.rsplit_once("::").map_or("", |(path, _)| path.rsplit("::").next().unwrap_or(path));
    let in_scope = (!owner.is_empty() && uses.globs.contains(owner)) || (uses.names.contains(name) && uses.names.contains(owner));
    if !in_scope {
        return false;
    }
    !uses.paths.contains_key(name) || rust_use_items_at(name, r, cx).is_none_or(|ids| ids.contains(&candidate.id))
}
