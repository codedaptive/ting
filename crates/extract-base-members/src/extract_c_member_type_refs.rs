//! A C, C++ or Objective-C class, struct or union references its members' declared types from the container, so
//! impact can reach it even when a member has no node (tree-sitter.ts `extractCMemberTypeRefs` at 4fdda779).

use crate::{c_member_type_names, is_unnamed_member_type, push_c_type_refs};
use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// `owner_index` is the class node in `result.nodes`; its name is what the members' own-name check skips.
pub(crate) fn extract_c_member_type_refs(ctx: &mut ExtractorContext, specifier: Node, owner_index: usize) {
    if !matches!(ctx.extractor.language(), Language::C | Language::Cpp | Language::Objc) || is_unnamed_member_type(specifier) {
        return;
    }
    let owner = &ctx.result.nodes[owner_index];
    let (name, id) = (owner.name.clone(), owner.id.clone());
    let types = c_member_type_names(specifier, &name, &ctx.walk_source());
    push_c_type_refs(ctx, types, &id);
}
