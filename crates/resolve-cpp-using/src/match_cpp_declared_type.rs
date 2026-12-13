//! `match_cpp_declared_type`: the type a C or C++ member or alias is declared with, by C++ name lookup.

use crate::cpp_declared_lookup::cpp_declared_lookup;
use crate::cpp_declared_memos::CppDeclaredMemos;
use resolve_cpp_lookup::CppLookup;
use resolve_cpp_syntax::cpp_parent_scope;
use resolve_cpp_syntax::cpp_type_segments;
use resolve_cpp_headers::defined_by_includer;
use crate::seen_from::seen_from;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Node, NodeKind};

/// The type `r` names from inside its holder, or None for no edge (fork `matchCppDeclaredType`, cpp-supertypes.ts:
/// 168-187). Every declared-type reference is answered here; ordinary name matching never sees one.
///
/// The name a macro renames it to at the reference's line (`CMacroRenameMemo::rename`: `#define sds hisds` in the
/// holder's file or a header that includes into it, certainly defined there) is looked up first
/// (`cpp_declared_lookup`, from the holder's scope, an alias's enclosing scope); when that lookup stops or finds
/// nothing, the name as written is. A type lookup found is linked at 0.9, the sole C type of the tail at 0.7. When
/// nothing is found, the one class, struct, union or enum of that name that a file including the holder's defines
/// (`defined_by_includer`: `struct dictEntry *e` in a header whose source defines the struct) is linked at 0.7. Only
/// types count, so a function or macro of the name is never a candidate, and the holder itself is no edge (a list's
/// own `next`).
pub fn match_cpp_declared_type(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<ResolvedRef> {
    let holder = ctx.get_node_by_id(&r.from_node_id)?;
    let written = r.reference_name.as_str();
    let visible = |n: &Node| seen_from(n, &holder.file_path, &r.file_path, r.line, ctx);
    let lookup = CppLookup {
        ctx,
        bases: memos.bases,
        includers: memos.includers,
        imports: memos.imports,
        file: &holder.file_path,
        line: r.line,
        visible: &visible,
    };
    let scope = match holder.kind {
        NodeKind::TypeAlias => cpp_parent_scope(&holder.qualified_name),
        _ => holder.qualified_name.as_str(),
    };
    let declared = |name: &str| cpp_declared_lookup(name, &holder, scope, memos, &lookup);
    let renamed = memos.renames.rename(
        written, &holder.file_path, r.line, r.language, ctx, memos.includers, memos.macros, memos.imports,
    );
    let found = match renamed.as_deref().map(declared) {
        Some(Some(Some(hit))) => Some(Some(hit)),
        _ => declared(written),
    };
    let (node, confidence, by) = match found {
        Some(Some((node, true))) => (node, 0.9, ResolvedBy::QualifiedName),
        Some(Some((node, false))) => (node, 0.7, ResolvedBy::ExactMatch),
        Some(None) => return None,
        None => {
            let path = cpp_type_segments(written)?.0.join("::");
            let includers = || memos.includers.includers(&holder.file_path, ctx, memos.imports);
            (defined_by_includer(&path, scope, ctx, includers)?, 0.7, ResolvedBy::ExactMatch)
        }
    };
    (node.id != holder.id).then(|| ResolvedRef::new(r, &node.id, confidence, by))
}
