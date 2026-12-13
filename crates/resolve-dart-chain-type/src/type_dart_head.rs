//! `type_dart_head`: what a named Dart chain head evaluates to.

use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_dart_members::{dart_enclosing_type, dart_function_named, dart_return_type};
use crate::dart_call_result::dart_call_result;
use crate::dart_value::DartValue;
use crate::dart_variable_type::dart_variable_type;
use resolve_dart_chain_text::DartChainHead;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// What the named head evaluates to (fork `typeDartHead`, `name-matcher.ts:5738-5770`). `this` and `super` are the
/// type around the call; a name written after `const`, `new` or `as` is an instance of it, one after `is` nothing. A
/// call (`called_head`) constructs a type or is what the function or callable variable returns. An uncalled type name,
/// or a capitalized name no Dart constant or variable carries (a type outside the project), is the type itself,
/// before a static member; any other name is what the variable it names is declared as (`dart_variable_type`).
/// `None` for a head that is no name.
pub(crate) fn type_dart_head(
    head: &DartChainHead,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    let DartChainHead::Name { name, type_args, call, keyword, .. } = head else {
        return None;
    };
    if name == "this" || name == "super" {
        let own = dart_enclosing_type(r, ctx)?;
        return Some(DartValue { type_name: own.name, via_super: name == "super", ..DartValue::default() });
    }
    match keyword.as_str() {
        "const" | "new" | "as" => return Some(DartValue { type_name: name.clone(), ..DartValue::default() }),
        "is" => return None,
        _ => {}
    }
    let named: Vec<Node> = ctx.get_nodes_by_name(name).into_iter().filter(|n| n.language == Language::Dart).collect();
    let is_type = named.iter().any(|n| DART_TYPE_KINDS.contains(&n.kind));
    if *call {
        return called_head(name, type_args, is_type, r, ctx, memo, depth);
    }
    let held = |n: &Node| matches!(n.kind, NodeKind::Constant | NodeKind::Variable);
    if is_type || (name.starts_with(|c: char| c.is_ascii_uppercase()) && !named.iter().any(held)) {
        return Some(DartValue { type_name: name.clone(), is_static: true, ..DartValue::default() });
    }
    dart_variable_type(name, r, ctx, memo, depth).map(|type_name| DartValue { type_name, ..DartValue::default() })
}

/// What a called head `name(…)` makes (fork `name-matcher.ts:5752-5763`): `Foo(…)` constructs a Foo; `foo(…)` is what
/// the function it means says it returns, or, a variable holding a callable (riverpod's `family(0)`), what its `call`
/// does.
fn called_head(
    name: &str,
    type_args: &[String],
    is_type: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    if is_type {
        return Some(DartValue { type_name: name.to_owned(), ..DartValue::default() });
    }
    if let Some(f) = dart_function_named(name, r, ctx, memo) {
        return dart_return_type(&f, type_args, ctx, memo).map(|type_name| DartValue { type_name, ..DartValue::default() });
    }
    let held = dart_variable_type(name, r, ctx, memo, depth)?;
    dart_call_result(&held, type_args, r, ctx, memo)
}
