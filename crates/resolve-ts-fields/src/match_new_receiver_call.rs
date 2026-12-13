//! `match_new_receiver_call`: a TS/JS method call on a freshly constructed receiver, `new C().m`.

use resolve_method_on_type::TypeSearch;
use crate::es5_prototype_method::es5_prototype_method;
use crate::new_receiver_class::new_receiver_class;
use crate::new_receiver_shape::new_receiver_shape;
use crate::ts_imported_type_file::ts_imported_type_file;
use resolve_method_on_type::resolve_method_on_pinned_type;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// A `new C().m` reference resolved through the class it constructs (fork `matchNewReceiverCall`, name-matcher.ts:
/// 31199-31222): the class `new_receiver_class` names, its method looked up at 0.9 as an instance method, preferring
/// the class in the file the call's file imports under the written name (`ts_imported_type_file`, so
/// `new m.Logger().info` binds to `m`'s `Logger::info` over a namesake); else a function assigned onto an ES5
/// constructor function's prototype (`es5_prototype_method`, 0.8); else `None`, as for a class with no project
/// declaration (`new URL(u).toString`). The fork's Java and C# branch (:31204-31206, `matchJavaCsharpNewReceiverCall`)
/// is not ported: only the TS/JS family reaches this.
pub(crate) fn match_new_receiver_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let cls = new_receiver_class(r, ctx, imports)?;
    let (written, method) = new_receiver_shape(&r.reference_name)?;
    resolve_method_on_pinned_type(
        &cls,
        method,
        r,
        ctx,
        TypeSearch { memo: swift, resolver: None },
        0.9,
        ResolvedBy::InstanceMethod,
        ts_imported_type_file(written, r, ctx, imports).as_deref(),
    )
    .or_else(|| es5_prototype_method(&cls, method, r, ctx))
}
