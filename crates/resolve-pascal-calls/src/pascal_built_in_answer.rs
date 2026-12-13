//! `pascal_built_in_answer`: the fork's answer for a Pascal reference whose name is a built-in or a standard unit's.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

use crate::is_bare_call::is_bare_call;
use crate::is_pascal_built_in::is_pascal_built_in;
use crate::match_pascal_nested_call::match_pascal_nested_call;
use crate::match_pascal_system_call::match_pascal_system_call;
use resolve_pascal_outline::PascalMemo;

/// The built-ins the fork's System unit names also hold (fork extraction/languages/pascal-system.ts:10-31,
/// `PASCAL_SYSTEM_NAMES`, met with `PASCAL_BUILT_INS`): a bare call to one is the fork's System call.
const SYSTEM_BUILT_INS: [&str; 35] = [
    "writeln", "write", "readln", "read", "inc", "dec", "ord", "chr", "length", "setlength", "high", "low", "assigned",
    "freeandnil", "format", "inttostr", "strtoint", "floattostr", "strtofloat", "trim", "uppercase", "lowercase", "pos",
    "copy", "delete", "insert", "now", "date", "time", "datetostr", "strtodate", "exit", "break", "continue", "abort",
];

/// `None` when `r` is not Pascal or its name is not a built-in or a standard unit's (see `is_pascal_built_in`): the
/// other strategies answer it. Otherwise `Some` of the fork's answer, in its order: a `calls` reference written bare
/// (see `is_bare_call`) to a System built-in is the System call's answer, which may be none (`isPascalSystemCall`
/// and `matchPascalSystemCall`, index.ts:1707); any other bare call is the nested call's link when it has one
/// (`matchPascalNestedCall`, index.ts:1711); everything else links nothing, as the fork drops a built-in
/// (index.ts:1774-1778, :3852-3862).
pub fn pascal_built_in_answer(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Pascal || !is_pascal_built_in(&r.reference_name) {
        return None;
    }
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_bare_call(r, ctx) {
        return Some(None);
    }
    if SYSTEM_BUILT_INS.contains(&r.reference_name.to_lowercase().as_str()) {
        return Some(match_pascal_system_call(r, ctx, memo));
    }
    Some(match_pascal_nested_call(r, ctx, memo))
}
