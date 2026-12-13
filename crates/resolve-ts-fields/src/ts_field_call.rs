//! `ts_field_call`: a TS/JS call on a field, given the type the field is declared with and its declaring class.

use crate::ts_declared_method::ts_declared_method;
use crate::ts_known_type_call::ts_known_type_call;
use crate::{ts_imported_type_file, ts_outside_type_declaration};
use resolve_method_on_type::resolve_method_on_pinned_type;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::Node;

/// The confidence of every this-field answer (fork `tsFieldCall`, `name-matcher.ts:31041-31068`).
const CONFIDENCE: f64 = 0.85;

/// The method `method` on a field whose declaration in `declaring` names the type `written` (`Service`,
/// `ns.Service`), at 0.85 as an instance method (fork `tsFieldCall`'s path for a named type,
/// `name-matcher.ts:31012-31068`; the fork's value-type path :31000-31011 is not reached, as `TsFieldRead` says).
/// The type is `written`'s last `.` segment and must start with an ASCII uppercase letter (:31013-31015). It is read
/// from `declaring`'s file and language when that is not `r`'s file (:31028-31030). The file that names it is the one
/// that file imports it from (`ts_imported_type_file`), else, for a package import, the project file declaring the
/// package's module (`ts_outside_type_declaration`; no edge when there is none), else `declaring`'s file when it is
/// not `r`'s (:31031-31036). Then, in order:
/// - `ts_known_type_call` on the type that file (or `declaring`'s) declares or names: its method, or no edge when its
///   whole supertype chain is known and lacks one (:31041-31042);
/// - among several same-named types' declarations of the method, the imported file's or the nearest
///   (`ts_declared_method`, :31043-31066);
/// - `resolve_method_on_pinned_type` with that file pinned (:31068). `match_ts_this_field_call`'s caller passes no
///   `SwiftMemo`, so a fresh one is made: this call's supertype lookups are not shared with the rest of the run.
pub(crate) fn ts_field_call(
    written: &str,
    declaring: &Node,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let type_name = written.rsplit('.').next().unwrap_or(written);
    if !type_name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let moved = declaring.file_path != r.file_path;
    let mut at = r.clone();
    if moved {
        at.file_path = declaring.file_path.clone();
        at.language = declaring.language;
    }
    let imported = match ts_imported_type_file(written, &at, ctx, imports) {
        Some(file) => Some(file),
        None => match ts_outside_type_declaration(written, type_name, &at, ctx, imports) {
            Some(ambient) => Some(ambient?),
            None => moved.then(|| at.file_path.clone()),
        },
    };
    let answer = |found: &Node| ResolvedRef::new(r, &found.id, CONFIDENCE, ResolvedBy::InstanceMethod);
    let file = imported.as_deref().unwrap_or(&at.file_path);
    if let Some(known) = ts_known_type_call(type_name, file, method, declaring, &at, ctx, imports) {
        return known.as_ref().map(answer);
    }
    if let Some(found) = ts_declared_method(type_name, method, imported.as_deref(), r, ctx) {
        return Some(answer(&found));
    }
    resolve_method_on_pinned_type(
        type_name,
        method,
        r,
        ctx,
        resolve_method_on_type::TypeSearch { memo: &SwiftMemo::default(), resolver: None },
        CONFIDENCE,
        ResolvedBy::InstanceMethod,
        imported.as_deref(),
    )
}
