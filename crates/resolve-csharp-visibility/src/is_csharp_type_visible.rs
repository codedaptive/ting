//! `is_csharp_type_visible`: whether a bare C# type name can mean a type, by namespace.

use resolve_csharp_scope::csharp_namespace_scope_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Fork `isCsharpTypeVisible` (`name-matcher.ts:8148-8159`): whether `r`'s bare type name can mean `n`. A type in the
/// global namespace (no `::` in its qualified name) is seen everywhere. Otherwise its namespace is what stands before
/// the first `::` (a nested type is judged by its outermost type's): an alias of `r`'s name in `r`'s file decides
/// alone, by naming exactly that type; else the type is seen from its namespace and the namespaces inside it, and
/// through a `using` of it.
pub(crate) fn is_csharp_type_visible(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    let Some((namespace, path)) = n.qualified_name.split_once("::") else {
        return true;
    };
    let scope = csharp_namespace_scope_of(&r.file_path, ctx, memo);
    if let Some(aliased) = scope.aliases.get(&r.reference_name) {
        return *aliased == format!("{namespace}.{}", path.replace("::", "."));
    }
    scope.namespaces.iter().any(|own| {
        own == namespace || own.strip_prefix(namespace).is_some_and(|inner| inner.starts_with('.'))
    }) || scope.usings.contains(namespace)
}
