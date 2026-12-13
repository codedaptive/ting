//! `ts_field_declaration`: how a TS/JS class's own body declares a field.

use crate::ts_call_ends_statement::ts_call_ends_statement;
use crate::ts_class_lines::ts_class_lines;
use crate::ts_field_line::TsFieldLine;
use crate::ts_field_memo::TsFieldMemo;
use crate::ts_field_on_line::ts_field_on_line;
use crate::ts_injects_instance::ts_injects_instance;
use crate::ts_wrapper_returns_argument::ts_wrapper_returns_argument;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

/// The declaration `on_line`, read on line `row` of `cls`'s `lines`, gives (fork `tsFieldRead`, `name-matcher.ts:
/// 30371-30383`, without its element type): a declaration with no wrapper and no injector as it is. A wrapper's or an
/// injector's call gives one only when it ends its statement (`ts_call_ends_statement`), a wrapper only when it
/// returns its argument (`ts_wrapper_returns_argument`), and an injector, bare or inside the wrapper, only when it
/// hands back an instance (`ts_injects_instance`); None otherwise.
fn field_read(
    on_line: TsFieldLine,
    cls: &Node,
    lines: &[String],
    row: usize,
    (r, ctx, imports, memo): (&UnresolvedRef, &dyn ResolutionContext, &JsImportResolver, &TsFieldMemo),
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    if on_line.via.is_none() && on_line.injector.is_none() {
        return Some(on_line);
    }
    let vouched = ts_call_ends_statement(lines, row, on_line.open)
        && on_line.via.as_ref().is_none_or(|via| ts_wrapper_returns_argument(cls, via, r, ctx, imports, memo, reading))
        && on_line.injector.is_none_or(|injector| ts_injects_instance(cls, injector, ctx, imports));
    vouched.then_some(on_line)
}

/// How `cls`'s body declares `field`: the first of its lines that holds the field (`ts_field_on_line`) and gives a
/// declaration (`field_read`) decides, a line that gives none read past (fork `tsFieldDeclaration`,
/// `name-matcher.ts:30312-30343`, the whole-token branch). A typed field, a `typeof` value type or a `new`
/// initializer gives its type, a constructor's `this.child = new Service()` included; a vouched wrapper gives the
/// type it is passed, a vouched injector the type it is given (its type argument when written). None when no line
/// gives one, so the walk up the bases goes on only then. `reading` holds the pairs of class id and field being
/// read (fork :30325-30326): a wrapper's holder field can lead back to one, which then gives none.
///
/// The answer is kept in `memo` by class id and field (fork `tsFieldDeclaration`'s memo, :30312-30326), but only
/// for a read begun with `reading` empty, and only when no `ts_named_class` answer was worked out without its memo
/// meanwhile (`position_probes`, a Python file's, which reads `r`'s position). Such a read is the same every time;
/// one begun inside another read (a wrapper's holder) depends on the pairs being read, so it neither reads nor
/// stores the memo. The fork stores every answer, those made inside a cycle included.
pub(crate) fn ts_field_declaration(
    cls: &Node,
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    let key = (cls.id.clone(), field.to_owned());
    if !reading.is_empty() {
        return declaration(cls, field, key, (r, ctx, imports, memo), reading);
    }
    if let Some(hit) = memo.declarations.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return hit.clone();
    }
    let probes = memo.position_probes.load(Ordering::Relaxed);
    let found = declaration(cls, field, key.clone(), (r, ctx, imports, memo), reading);
    if memo.position_probes.load(Ordering::Relaxed) == probes {
        memo.declarations.lock().unwrap_or_else(PoisonError::into_inner).insert(key, found.clone());
    }
    found
}

/// `ts_field_declaration`'s reading of `cls`'s lines, `key` held in `reading` while it runs; None when `key` is
/// already being read.
fn declaration(
    cls: &Node,
    field: &str,
    key: (String, String),
    walk: (&UnresolvedRef, &dyn ResolutionContext, &JsImportResolver, &TsFieldMemo),
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    if !reading.insert(key.clone()) {
        return None;
    }
    let lines = ts_class_lines(cls, walk.1, walk.3);
    let found = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains(field))
        .find_map(|(row, line)| field_read(ts_field_on_line(line, field)?, cls, &lines, row, walk, reading));
    reading.remove(&key);
    found
}
