//! `match_ts_this_field_call`: resolve a TS/JS call on a field of the caller's own class.

use crate::ts_field_call::ts_field_call;
use resolve_ts_declarations::TsFieldMemo;
use resolve_ts_declarations::TsFieldRead;
use crate::ts_field_through_bases::ts_field_through_bases;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{same_language_family, ResolvedRef, UnresolvedRef};
use ::shared::{Node, NodeKind};

/// The type the field is declared with and the class that declares it. The owners are the classes and components
/// named by the last `::` segment before the caller's own name, in the reference's file and language family, in index
/// order (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30853`, the calling class's own declaration); each is
/// read with its bases (`ts_field_through_bases`) and the first that declares the field decides. An owner whose
/// nearest declaration this port does not read (`TsFieldRead::Unhandled`) yields nothing, and the next owner is read.
fn field_type(
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
) -> Option<(String, Node)> {
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    let cut = caller.qualified_name.rfind("::").filter(|&cut| cut > 0)?;
    let owner = caller.qualified_name[..cut].rsplit("::").next().filter(|o| !o.is_empty())?;
    ctx.get_nodes_by_name(owner)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Component))
        .filter(|n| same_language_family(n.language, r.language) && n.file_path == r.file_path)
        .find_map(|cls| match ts_field_through_bases(&cls, field, r, ctx, imports, memo, 0)? {
            (TsFieldRead::Type(type_name), declaring) => Some((type_name, declaring)),
            (TsFieldRead::Unhandled, _) => None,
        })
}

/// The method `method` on the type of `this.<field>`, the caller's class's field or one a class it extends declares,
/// for a TS/JS call written `this.<field>.<method>()` (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30881`),
/// at 0.85 as an instance method. The type is the one the field's nearest declaration names (`field_type`), and the
/// method is the one `ts_field_call` finds on it from the declaring class's file (fork `tsFieldCall` :31012-31068);
/// bases, supertypes and imported types are found through `imports`, the run's import resolver, and the class lines,
/// field declarations and named classes the walk reads are kept in `memo`. None, never another
/// path, for an empty or dotted field, a private `#f` or element `f[]` field (the shapes fork
/// `name-matcher.ts:24448-24459` sends here, which this port does not read), a caller outside a class, an owner
/// declared only in another file (the fork's lookup of a same-named class elsewhere, :30867-30880, is not ported), or
/// a field whose declaration in every same-file owner this port cannot read (`TsFieldRead::Unhandled`; an Unhandled
/// first owner passes to the next).
pub fn match_ts_this_field_call(
    field: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
) -> Option<ResolvedRef> {
    // Fork :30828 declines an empty or dotted field. `ts_field_on_line` matches neither, nor `next[]`, so of these
    // declines only `#` changes an answer; the rest keep the fork's early exit.
    if field.is_empty() || field.contains(['.', '#', '[']) {
        return None;
    }
    let (written, declaring) = field_type(field, r, ctx, imports, memo)?;
    ts_field_call(&written, &declaring, method, r, ctx, imports)
}
