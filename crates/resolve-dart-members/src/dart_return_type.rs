//! `dart_return_type`: the type a Dart function's call gives.

use std::sync::PoisonError;

use resolve_dart_chain_text::dart_simple_type_name;
use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_member_types::class_type_parameters;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The Dart function `f`'s declared return type as a simple name (fork `dartReturnType`, `name-matcher.ts:5850-5871`),
/// a type parameter of its own replaced by the type argument the call gives at its position, `type_args` (`T
/// read<T>()` called as `read<Foo>()` is a `Foo`; no argument there, `None`). A type parameter of the type declaring
/// it (`State get state` in `BlocBase<State>`) says nothing without the receiver's own arguments: `None`. The return
/// type and the function's own type parameters (`class_type_parameters`, read from its head) are kept in `memo` per
/// node id until `DartMemo::clear`, worked out with the chain memo's lock released.
pub fn dart_return_type(
    f: &Node,
    type_args: &[String],
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<String> {
    let known = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).return_types.get(&f.id).cloned();
    let (type_name, own) = match known {
        Some(info) => info,
        None => {
            let info = declared(f, ctx);
            memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).return_types.insert(f.id.clone(), info.clone());
            info
        }
    }?;
    let Some(at) = own.iter().position(|p| *p == type_name) else {
        return Some(type_name);
    };
    type_args.get(at).filter(|arg| !arg.is_empty()).and_then(|arg| dart_simple_type_name(arg))
}

/// `f`'s return type as a simple name and the type parameters it declares, `None` when it has no return type the
/// typing reads or that type is a type parameter of the type around it (fork `name-matcher.ts:5856-5863`).
fn declared(f: &Node, ctx: &dyn ResolutionContext) -> Option<(String, Vec<String>)> {
    let type_name = f.return_type.as_deref().and_then(dart_simple_type_name)?;
    // `static T of<T …>(…)` in `BlocProvider<T …>`: the function's own parameter is the one meant.
    let own = class_type_parameters(f, ctx);
    let owner = f
        .qualified_name
        .rsplit_once("::")
        .filter(|(path, _)| !path.is_empty() && !own.contains(&type_name))
        .and_then(|(path, _)| {
            ctx.get_nodes_in_file(&f.file_path).into_iter().find(|n| {
                DART_TYPE_KINDS.contains(&n.kind)
                    && n.qualified_name == path
                    && n.start_line <= f.start_line
                    && n.end_line >= f.end_line
            })
        });
    if owner.is_some_and(|owner| class_type_parameters(&owner, ctx).contains(&type_name)) {
        return None;
    }
    Some((type_name, own))
}
