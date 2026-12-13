//! `php_typed_receiver`: a dotted PHP call decided by its receiver's declared type.

use resolve_method_on_type::TypeSearch;
use resolve_method_owners::is_undeclared_type_name;
use resolve_local_types::infer_local_receiver_type;
use resolve_method_on_type::resolve_method_on_type;
use crate::php_ancestry::php_ancestry;
use crate::php_model_factory_local_type::php_model_factory_local_type;
use crate::php_type_method::php_type_method;
use crate::php_type_qn::php_type_qn;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// The typed step of `matchMethodCall` as it runs for a dotted PHP call `receiver.method` (fork name-matcher.ts
/// :24577-24896), and whether a declaration of the receiver's type was found. The first value is the decided answer
/// (`Some(None)` for a decided no-edge), `None` leaving the call to the guesses; the second is the fork's
/// `declaredReceiver`, which keeps the guesses off a class named after the receiver.
///
/// The type is the local's or parameter's declaration (`infer_local_receiver_type`), else the Eloquent model a static
/// factory gave it (`php_model_factory_local_type`, :24636); no type, nothing decided. Then the PHP block
/// (:24820-24836): the method the type named in the file has or reaches (`php_type_qn`, `php_type_method`) answers at
/// 0.9 as an instance method. The receiver is declared when the project declares that type. A declared type whose
/// ancestry stays in the repository and that has no `__call` is whole, and its lacking the method skips
/// `resolve_method_on_type`; any other type takes that lookup on the type as written, at 0.9 (the fork passes PHP no
/// import pin, :24793-24802). Last, a type name no project class has (`is_undeclared_type_name` on the type's last
/// `.` segment; a type constructed as `new \App\Logger` keeps its leading `\`, so it never qualifies) decides no edge
/// (:24896).
pub fn php_typed_receiver(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> (Option<Option<ResolvedRef>>, bool) {
    let Some(inferred) =
        infer_local_receiver_type(receiver, r, ctx).or_else(|| php_model_factory_local_type(receiver, r, ctx))
    else {
        return (None, false);
    };
    let qn = php_type_qn(&inferred, &r.file_path, ctx);
    let on_type = php_type_method(&qn, method, ctx);
    if let Some(Some(found)) = &on_type {
        return (Some(Some(ResolvedRef::new(r, &found.id, 0.9, ResolvedBy::InstanceMethod))), true);
    }
    let declared = on_type.is_some();
    let whole = declared
        && !php_ancestry(std::slice::from_ref(&qn), ctx).leaves_repo
        && php_type_method(&qn, "__call", ctx).flatten().is_none();
    if !whole {
        if let Some(found) = resolve_method_on_type(&inferred, method, r, ctx, TypeSearch { memo: swift, resolver: None }, 0.9, ResolvedBy::InstanceMethod) {
            return (Some(Some(found)), declared);
        }
    }
    if is_undeclared_type_name(inferred.rsplit('.').next().unwrap_or(&inferred), r, ctx) {
        return (Some(None), declared);
    }
    (None, declared)
}
