//! `ts_wrapper_returns_argument`: whether the wrapper a TS/JS field initializer calls hands back its argument.

use crate::ts_class_methods::ts_class_methods;
use crate::ts_field_line_through_bases::ts_field_line_through_bases;
use crate::ts_field_memo::TsFieldMemo;
use crate::ts_named_class::ts_named_class;
use crate::ts_returns_its_argument::ts_returns_its_argument;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;

/// Whether the wrapper `this.<method>` or `this.<holder>.<method>` that a field initializer of `cls` calls returns
/// its argument (fork `tsWrapperReturnsArgument`, `name-matcher.ts:30455-30479`). The owner of the method is `cls`
/// without a holder; with one, the class the holder field is declared as, read through `cls` and its bases
/// (`ts_field_line_through_bases`, the pairs in `reading` giving no declaration) and named from the class it is
/// written in (`ts_named_class`), when it is a plain type: no value's type and no array (a holder declared by a
/// wrapper or an injector is read only once vouched for). True when the owner's methods of that name
/// (`ts_class_methods`) are at least one and each `ts_returns_its_argument`. The fork's memo per context is not ported.
pub(crate) fn ts_wrapper_returns_argument(
    cls: &Node,
    via: &(Option<String>, String),
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
    reading: &mut HashSet<(String, String)>,
) -> bool {
    let (holder, method) = via;
    let owner = match holder {
        None => Some(cls.clone()),
        Some(holder) => ts_field_line_through_bases(cls, holder, r, ctx, imports, memo, 0, reading)
            .filter(|(held, _)| !held.value_type && !held.array)
            .and_then(|(held, declaring)| ts_named_class(&held.type_name, &declaring, r, ctx, imports, memo)),
    };
    let Some(owner) = owner else {
        return false;
    };
    let methods = ts_class_methods(&owner, method, r, ctx, imports, memo, 0);
    !methods.is_empty() && methods.iter().all(|m| ts_returns_its_argument(m, ctx))
}
