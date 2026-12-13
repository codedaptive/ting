//! `ts_known_type_call`: a TS/JS method on a type a file declares or names, through its supertypes.

use crate::ts_method_up_chain::ts_method_up_chain;
use crate::ts_named::TsNamed;
use crate::ts_named_type::ts_named_type;
use crate::ts_type_declared_in::ts_type_declared_in;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The method `method` on the class or interface `type_name` (fork `tsKnownTypeCall`, `name-matcher.ts:30699-30718`).
/// The type is the one `file` declares (`ts_type_declared_in`), else the one `type_name` names in `at`'s file
/// (`ts_named_type`, nothing skipped, as the fork's `id: ''`) unless that is `Outside`. Then
/// `Some(Some(m))` when the type or a supertype has the method (`ts_method_up_chain`), `Some(None)` when the whole
/// chain is known and none has it (a package's method: `Emitter extends lsp.Emitter` has no project `fire`). `None`,
/// for the caller's own fallback, when the type is not found or a supertype is missing. `at` is the node whose file
/// and language the caller reads the type from. The fork's `tsAliasedType` step (:30712, a type alias standing for a
/// class or interface) is not ported: an alias is not found, so the answer is None.
pub(crate) fn ts_known_type_call(
    type_name: &str,
    file: &str,
    method: &str,
    at: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Option<Node>> {
    let known = ts_type_declared_in(file, type_name, ctx).or_else(|| {
        match ts_named_type(type_name, at, None, r, ctx, imports) {
            TsNamed::Found(node) => Some(node),
            TsNamed::Outside | TsNamed::Missing => None,
        }
    })?;
    match ts_method_up_chain(&known, method, r, ctx, imports, 0) {
        (Some(found), _) => Some(Some(found)),
        (None, true) => Some(None),
        (None, false) => None,
    }
}
