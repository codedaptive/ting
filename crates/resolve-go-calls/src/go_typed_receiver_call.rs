//! `go_typed_receiver_call`: a Go call on a plain variable, decided by the variable's declaration.

use resolve_standard_methods::go_std_method_name;
use resolve_method_owners::is_undeclared_type_name;
use resolve_go_types::{go_declared_type_package, go_has_no_project_methods, go_method_on_type, go_unread_file_declares, is_go_outside_package};
use resolve_go_values::go_valued_has_no_project_methods;
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use crate::infer_go_local_receiver::infer_go_local_receiver;
use crate::GoReceiverDecl;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// The Go typed-receiver step of the fork's `matchMethodCall` for `receiver.method` whose receiver has no `.`
/// (name-matcher.ts:24508, :24577-24900): the receiver's type from its declaration (`infer_go_local_receiver`), then
/// the method on that type in the package that declares it (`go_method_on_type`, :24834-24842). `Some` decides, an
/// edge or none; `None` leaves the call open. No edge for:
/// - a receiver declared as a type literal, or given a value of no named type or of an outside one (:24663-24665, :24788);
/// - a standard method name (`go_std_method_name`: `String`, `Err`, `Lock`) on a variable no declaration types whose
///   value comes from an outside package (`ctx, cancel := context.WithTimeout(…)`, :24673-24676);
/// - a local bound from a type assertion, whose asserted type alone is looked in (:24776-24778);
/// - a type from outside the project, or an alias of one (`w http.ResponseWriter`, :24779-24785);
/// - once the type lacks the method: a standard method name on a declared or valued type (:24885), a method the type
///   declares in a file the index couldn't read (:24889), a type no project class, struct or interface is named
///   (:24896).
///
/// Any other method the type lacks leaves the call open, as an untyped receiver does.
pub(crate) fn go_typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let go_std = go_std_method_name(method);
    let (inferred, decl) = infer_go_local_receiver(receiver, r, ctx, go);
    if matches!(decl.declared, Some(None)) || matches!(decl.valued, Some(None)) {
        return Some(None);
    }
    if go_std && decl.declared.is_none() && decl.asserted.is_none() {
        let from = go_ref_local_decl(receiver, r, ctx, go).and_then(|d| d.from);
        if from.is_some_and(|from| is_go_outside_package(&from, &r.file_path, ctx, go)) {
            return Some(None);
        }
    }
    let type_name = inferred?;
    if let Some(asserted) = decl.asserted {
        let by = ResolvedBy::InstanceMethod;
        return Some(asserted.and_then(|a| go_method_on_type(&a.name, method, r, ctx, go, Some(&a.dir), 0.9, by, 0)));
    }
    if has_no_project_methods(&decl, r, ctx, go) {
        return Some(None);
    }
    let pkg_dir = go_declared_type_package(decl.raw.as_deref(), decl.file.as_deref().unwrap_or(&r.file_path), ctx, go);
    let by = ResolvedBy::InstanceMethod;
    if let Some(found) = go_method_on_type(&type_name, method, r, ctx, go, pkg_dir.as_deref(), 0.9, by, 0) {
        return Some(Some(found));
    }
    let typed = decl.declared.is_some() || decl.valued.is_some();
    let ruled_out = (go_std && typed)
        || pkg_dir.is_some_and(|dir| go_unread_file_declares(&type_name, method, &dir, ctx, go))
        || is_undeclared_type_name(type_name.rsplit('.').next().unwrap_or(&type_name), r, ctx);
    ruled_out.then_some(None)
}

/// Whether the declared type, or the valued one read in the file that writes it, is from outside the project or an
/// alias of such a type.
fn has_no_project_methods(decl: &GoReceiverDecl, r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    let declared = decl.declared.as_ref().and_then(Option::as_deref);
    let valued = decl.valued.as_ref().and_then(Option::as_ref);
    declared.is_some_and(|d| go_has_no_project_methods(d, r, ctx, go))
        || valued.is_some_and(|v| go_valued_has_no_project_methods(v, ctx, go))
}
