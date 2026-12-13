//! `match_object_path_member`: `member` on the object a dotted path names (fork name-matcher.ts:16099).

use crate::holder_path::holder_path;
use crate::holder_scope_at::holder_scope_at;
use crate::resolve_object_literal_binding::resolve_object_literal_binding;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::object_literal::is_object_literal_language;
use ::resolve_base::object_literal::resolve_object_literal_member;
use ::resolve_base::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::NodeKind;

/// The confidence of a member found in its holder (fork name-matcher.ts:16113).
const CONFIDENCE: f64 = 0.85;

/// `member` on the object `path` names at `r` (fork `resolveObjectPathMember`, name-matcher.ts:16087-16149), for a
/// call written on the path itself (the fork's `host` null): `App` for `App.init()` (the caller passes only a
/// receiver holding no `.`, so `App.utils.fmt()` never reaches here). The holders are the constants and variables of
/// the object-literal languages and the reference's language family whose path (`holder_path`) is `path`. `None` when
/// there are none (the fork's `undefined`: the caller tries its other strategies). Of those in the reference's file
/// that it can see (`holder_scope_at`), only the nearest are tried, an outer one being shadowed where an inner one
/// exists: the first with the member (`resolve_object_literal_member` at 0.85, instance-method, else
/// `resolve_object_literal_binding`) answers, and `Some(None)` when none has it (the fork's `null`). With holders but
/// none the reference can see in its file, `Some(None)`: the fork's global-holder branch (a `window.App = {…}`
/// anywhere, or a classic script's top-level `App`, when the file neither imports nor binds the root, with its
/// directory tie-break) is not ported.
pub fn match_object_path_member(
    path: &str,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let tail = path.rsplit('.').next().unwrap_or(path);
    let named: Vec<_> = ctx
        .get_nodes_by_name(tail)
        .into_iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Constant | NodeKind::Variable)
                && is_object_literal_language(n.language)
                && same_language_family(n.language, r.language)
                && holder_path(n) == path
        })
        .collect();
    if named.is_empty() {
        return None;
    }
    let mut local: Vec<_> = named
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .filter_map(|n| holder_scope_at(n, r, ctx).map(|depth| (depth, n)))
        .collect();
    local.sort_by(|a, b| b.0.cmp(&a.0));
    let Some(&(nearest, _)) = local.first() else {
        return Some(None);
    };
    Some(local.iter().take_while(|(depth, _)| *depth == nearest).find_map(|(_, holder)| {
        resolve_object_literal_member(holder, member, r, ctx, CONFIDENCE, ResolvedBy::InstanceMethod)
            .or_else(|| resolve_object_literal_binding(holder, member, r, ctx, imports))
    }))
}
