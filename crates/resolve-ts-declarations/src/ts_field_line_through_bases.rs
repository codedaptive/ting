//! `ts_field_line_through_bases`: the line declaring a TS/JS field on a class or the nearest class it extends.

use crate::ts_base_walk_depth::TS_BASE_WALK_DEPTH;
use crate::ts_field_declaration::ts_field_declaration;
use crate::ts_field_line::TsFieldLine;
use crate::ts_field_memo::TsFieldMemo;
use crate::ts_named_class::ts_named_class;
use resolve_method_owners::declared_supertypes;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;

/// `field`'s declaration on `cls`, `depth` classes up from where the walk began, with the class it is written in
/// (fork `tsFieldThroughBases`, `name-matcher.ts:30892-30909`): `cls`'s own (`ts_field_declaration`, which gives
/// none for a pair of class and field in `reading`); else None at `TS_BASE_WALK_DEPTH`; else the first found up
/// each class `cls`'s head extends (`declared_supertypes`), each the class `cls`'s file names by it
/// (`ts_named_class`), a class not found or `cls` itself skipped.
pub fn ts_field_line_through_bases(
    cls: &Node,
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
    depth: usize,
    reading: &mut HashSet<(String, String)>,
) -> Option<(TsFieldLine, Node)> {
    if let Some(line) = ts_field_declaration(cls, field, r, ctx, imports, memo, reading) {
        return Some((line, cls.clone()));
    }
    if depth >= TS_BASE_WALK_DEPTH {
        return None;
    }
    declared_supertypes(cls, ctx).iter().find_map(|name| {
        let base = ts_named_class(name, cls, r, ctx, imports, memo).filter(|base| base.id != cls.id)?;
        ts_field_line_through_bases(&base, field, r, ctx, imports, memo, depth + 1, reading)
    })
}
