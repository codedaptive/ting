//! `is_import_shadowed_by_js_binding`: whether an import's link is a name the calling JS/TS function binds itself
//! (fork `name-matcher.ts:13919-13938`).

use resolve_written_receiver::bare_call_receiver;
use resolve_js_bindings::is_js_locally_bound;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::source_text::is_plain_identifier;
use resolve_javascript::is_js_family;
use resolve_js_code_binds_name::js_binding_encloses_reference;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, NodeKind, ReferenceKind};

/// Whether `found`, the import's answer for `r`, is the file's import of `r`'s name while the calling JS/TS function
/// binds that name itself in a scope that holds at `r` (`js_binding_encloses_reference`): express's `render` holds
/// `var View = this.get('view')` above `new View(…)`, though the file has `var View = require('./view')`. Only a
/// call, value, function reference or construction of a plain identifier asks; the target must carry the name and be
/// a value (a local hides no interface or type alias); `r`'s node must be a function or method spanning `r`'s line,
/// with the target outside it; the file must bind the name somewhere (`is_js_locally_bound`, read through `memo`);
/// and a call written on a receiver is no local's.
pub fn is_import_shadowed_by_js_binding(
    found: &ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    let local_kind = matches!(
        r.reference_kind,
        ReferenceKind::FunctionRef
            | ReferenceKind::Edge(EdgeKind::Calls | EdgeKind::References | EdgeKind::Instantiates)
    );
    if !is_js_family(r.language) || !local_kind || !is_plain_identifier(&r.reference_name) {
        return false;
    }
    let Some(target) = ctx.get_node_by_id(&found.target_node_id) else {
        return false;
    };
    if target.name != r.reference_name || matches!(target.kind, NodeKind::Interface | NodeKind::TypeAlias) {
        return false;
    }
    let Some(func) = ctx.get_node_by_id(&r.from_node_id) else {
        return false;
    };
    if !matches!(func.kind, NodeKind::Function | NodeKind::Method) || func.start_line > r.line || func.end_line < r.line {
        return false;
    }
    if target.file_path == r.file_path && (func.start_line..=func.end_line).contains(&target.start_line) {
        return false;
    }
    if !is_js_locally_bound(&r.reference_name, &r.file_path, ctx, memo) {
        return false;
    }
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && bare_call_receiver(r, ctx).is_some() {
        return false;
    }
    js_binding_encloses_reference(&r.reference_name, &func, r, ctx)
}
