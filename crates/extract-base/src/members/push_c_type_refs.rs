//! C and C++ type names become `references` from their owner, read at the name (tree-sitter.ts `pushCTypeRefs`
//! at 4fdda779).

use crate::members::CTypeName;
use crate::context::NativeWalker;
use crate::types::emit_type_ref;
pub(crate) fn push_c_type_refs(ctx: &mut NativeWalker, types: Vec<CTypeName>, owner: &str) {
    for ty in types {
        emit_type_ref(ctx, &ty.name, ty.node, owner);
    }
}
