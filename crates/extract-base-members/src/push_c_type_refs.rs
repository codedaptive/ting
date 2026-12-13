//! C and C++ type names become `references` from their owner, read at the name (tree-sitter.ts `pushCTypeRefs`
//! at 4fdda779).

use crate::CTypeName;
use extract_base_context::ExtractorContext;
use extract_base_types::emit_type_ref;
pub(crate) fn push_c_type_refs(ctx: &mut ExtractorContext, types: Vec<CTypeName>, owner: &str) {
    for ty in types {
        emit_type_ref(ctx, &ty.name, ty.node, owner);
    }
}
