//! `is_js_out_of_repo_ref`: whether a JS-family reference names what its file binds from a package outside the
//! repository, and if so which declarations of the name may still answer it.

use crate::is_out_of_repo_binding::is_out_of_repo_binding;
use resolve_call_syntax::is_js_family;
use resolve_name_memo::is_receiver_less_call;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// How exact-name matching treats `r` (fork name-matcher.ts:14506-14538). `None`: `r` is no JS-family reference to a
/// plain name the file binds from a package outside the repository (`is_out_of_repo_binding`), or it is a `calls`
/// reference written with a receiver (a member, not the binding), so exact-name matching takes it on the full pool.
/// `Some(shadows)`: only a node whose id is in `shadows` may answer it, the fork's `sameName` narrowed to
/// `innerScopeShadows`. That is empty for any kind but `calls`, and for a receiver-less call no declaration of the name
/// inside a function or method of the file shadows. Checked cheapest first: the language and the name's shape, the
/// file's cached imports, the kind, the source line (read through `exact`), the node scan.
pub fn is_js_out_of_repo_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    exact: &ExactNameMemo,
) -> Option<Vec<String>> {
    let name = r.reference_name.as_str();
    if !is_js_family(r.language) || !is_plain_js_name(name) || !is_out_of_repo_binding(name, r, ctx, imports) {
        return None;
    }
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return Some(Vec::new());
    }
    // Fork `isBareJsCall` (name-matcher.ts:4447): the call's line, read through `exact`, shows no receiver.
    is_receiver_less_call(r, ctx, exact).then(|| inner_scope_shadows(name, r, ctx))
}

/// The fork's `/^[A-Za-z_$][\w$]*$/` (ASCII `\w`): a bare identifier, no member path.
fn is_plain_js_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$'))
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$'))
}

/// The ids of the nodes named `name` in `r`'s file that lie inside one of the file's functions or methods by lines, on
/// fewer lines than it (fork `innerScopeShadows`, name-matcher.ts:14180-14189): such a declaration shadows the import.
/// A top-level one is the import's own binding, and on a one-line file nothing lies on fewer lines than anything.
fn inner_scope_shadows(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<String> {
    let local: Vec<_> = ctx.shared_nodes_by_name(name).iter().filter(|n| n.file_path == r.file_path).cloned().collect();
    if local.is_empty() {
        return Vec::new();
    }
    let scopes: Vec<_> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|s| matches!(s.kind, NodeKind::Function | NodeKind::Method))
        .collect();
    local
        .into_iter()
        .filter(|n| {
            scopes.iter().any(|s| {
                s.id != n.id
                    && s.start_line <= n.start_line
                    && s.end_line >= n.end_line
                    && (s.start_line < n.start_line || s.end_line > n.end_line)
            })
        })
        .map(|n| n.id)
        .collect()
}
