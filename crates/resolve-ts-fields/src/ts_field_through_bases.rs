//! `ts_field_through_bases`: a TS/JS field's declaration on a class or the nearest class it extends.

use resolve_ts_declarations::ts_field_line_through_bases;
use resolve_ts_declarations::TsFieldMemo;
use resolve_ts_declarations::TsFieldRead;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;

/// `field`'s declaration on `cls` or the nearest class it extends, `depth` classes up from the calling class, with
/// the class it is written in (fork `tsFieldThroughBases`, `name-matcher.ts:30892-30909`, walked by
/// `ts_field_line_through_bases` with no pair of class and field yet being read). A class's line that gives no
/// declaration, such as a wrapper not known to return its argument or an injector not known to hand back an
/// instance, is read past, and the class's bases are read when none of its lines gives one. The declaration found is
/// a `TsFieldRead::Type`, or `Unhandled` for a `typeof` value type, which ends the walk there.
pub(crate) fn ts_field_through_bases(
    cls: &Node,
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
    depth: usize,
) -> Option<(TsFieldRead, Node)> {
    let (line, declaring) = ts_field_line_through_bases(cls, field, r, ctx, imports, memo, depth, &mut HashSet::new())?;
    let read = if line.value_type {
        TsFieldRead::Unhandled
    } else {
        TsFieldRead::Type(line.type_name)
    };
    Some((read, declaring))
}
