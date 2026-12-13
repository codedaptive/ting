//! `cpp_class_written`: the C++ class a type name written in a holder's scope names, by C++ name lookup.

use resolve_cpp_using::cpp_declared_lookup;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_cpp_lookup::CppLookup;
use resolve_cpp_templates::is_cpp_class;
use resolve_cpp_using::seen_from;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The class, struct or union `written` names from `scope` in `holder`, for the reference `r` (fork `cppClassWritten`
/// as `matchCppDeclaredTypeCall` reads it, name-matcher.ts:18462-18490: `found?.exact && CPP_CLASS_KINDS.has(...)`).
/// The name is looked up by `cpp_declared_lookup` at `holder`'s file and `r`'s line, through what code there can see
/// (`seen_from`). None when the lookup stops, finds nothing, finds only the sole C type of that tail, or finds a type
/// that is no class (an enum or an alias).
pub(crate) fn cpp_class_written(
    written: &str,
    holder: &Node,
    scope: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Node> {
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
    match cpp_declared_lookup(written, holder, scope, memos, &lookup) {
        Some(Some((node, true))) if is_cpp_class(&node) => Some(node),
        _ => None,
    }
}
