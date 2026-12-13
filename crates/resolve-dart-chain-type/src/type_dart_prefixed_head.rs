//! `type_dart_prefixed_head`: what the first link after a Dart import prefix evaluates to.

use resolve_dart_chain_text::DartChainLink;
use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_dart_members::{dart_prefixed_decls, dart_return_type};
use crate::dart_call_result::dart_call_result;
use crate::dart_constant_type::dart_constant_type;
use crate::dart_value::DartValue;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// What the first link after the import prefix `prefix` evaluates to (fork `typeDartPrefixedHead`,
/// `name-matcher.ts:5779-5795`), read from the top-level declarations the prefixed import brings in
/// (`dart_prefixed_decls`): `p.Provider` is the type before a static member and `p.Report(…)` an instance, of the one
/// file declaring it when only one does; `p.make(…)` is what the one function says it returns; `p.config` is what the
/// one constant or variable holds, and `p.config(…)` what that value's `call` returns. `None` when the import brings
/// in none of that name (a package outside the repository, whatever the project declares under the name elsewhere),
/// or several that are no type.
pub(crate) fn type_dart_prefixed_head(
    prefix: &str,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    let found = dart_prefixed_decls(prefix, &link.name, r, ctx, memo);
    let types: Vec<_> = found.iter().filter(|n| DART_TYPE_KINDS.contains(&n.kind)).collect();
    if let Some(first) = types.first() {
        let owner = (types.len() == 1).then(|| first.file_path.clone());
        return Some(DartValue { type_name: link.name.clone(), is_static: !link.call, via_super: false, owner });
    }
    let [decl] = found.as_slice() else {
        return None;
    };
    match decl.kind {
        NodeKind::Function => link
            .call
            .then(|| dart_return_type(decl, &link.type_args, ctx, memo))
            .flatten()
            .map(|type_name| DartValue { type_name, ..DartValue::default() }),
        NodeKind::Constant | NodeKind::Variable => {
            let held = dart_constant_type(decl, r, ctx, memo, depth)?;
            if link.call {
                return dart_call_result(&held, &link.type_args, r, ctx, memo);
            }
            Some(DartValue { type_name: held, ..DartValue::default() })
        }
        _ => None,
    }
}
