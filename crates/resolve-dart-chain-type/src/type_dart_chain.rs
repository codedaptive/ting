//! `type_dart_chain`: what a Dart chain evaluates to, link by link.

use resolve_dart_chain_text::{DartChain, DartChainHead, DartChainLink, dart_simple_type_name};
use resolve_dart_library::dart_import_prefixes;
use resolve_dart_members::is_dart_name_hidden;
use crate::dart_link_declared::dart_link_declared;
use crate::dart_type_argument_lookups::DART_TYPE_ARGUMENT_LOOKUPS;
use crate::dart_value::DartValue;
use crate::type_dart_head::type_dart_head;
use crate::type_dart_link::type_dart_link;
use crate::type_dart_paren::type_dart_paren;
use crate::type_dart_prefixed_head::type_dart_prefixed_head;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The deepest nesting typed (fork `name-matcher.ts:5664`, `depth > 3`): each parenthesized operand, initializer and
/// constant read types a chain one level deeper, so a cycle of initializers ends.
const MAX_DEPTH: u32 = 3;

/// What `chain` evaluates to, link by link (fork `typeDartChain`, `name-matcher.ts:5663-5700`), or `None` where the
/// evidence runs out. A string head is a `String`; a head that is an import prefix starts the chain at the link
/// after it (`p.Provider.autoDispose`); `const Foo.named(…)` and `new Foo.named(…)` take the named constructor as
/// the head's own. Every `toString()` is a `String`, whatever it is called on, an unknown receiver included, as
/// the fork does. A lookup of `DART_TYPE_ARGUMENT_LOOKUPS` that nothing declared answers for hands back its one type
/// argument (`context.read<LoginCubit>()`); otherwise a link the type does not answer leaves the chain untyped.
pub(crate) fn type_dart_chain(
    chain: &DartChain,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    if depth > MAX_DEPTH {
        return None;
    }
    let (mut value, skip) = type_head(chain, r, ctx, memo, depth);
    for link in chain.links.iter().skip(skip) {
        if link.name == "toString" && link.call && link.type_args.is_empty() {
            value = Some(DartValue { type_name: "String".into(), ..DartValue::default() });
            continue;
        }
        let next = value.as_ref().and_then(|v| type_dart_link(v, link, r, ctx, memo, depth));
        value = next.or_else(|| given_type(value.as_ref(), link, r, ctx, memo));
    }
    value
}

/// What the head evaluates to, and how many links it takes as its own: the link after an import prefix, or the named
/// constructor `const` / `new` write (fork `name-matcher.ts:5668-5683`).
fn type_head(
    chain: &DartChain,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> (Option<DartValue>, usize) {
    let DartChainHead::Name { name, type_args, call, keyword, at } = &chain.head else {
        return match chain.head {
            DartChainHead::String => (Some(DartValue { type_name: "String".into(), ..DartValue::default() }), 0),
            _ => (type_dart_paren(&chain.head, r, ctx, memo, depth), 0),
        };
    };
    let first = chain.links.first();
    if let Some(first) = first.filter(|f| !*call && type_args.is_empty() && !f.index) {
        if dart_import_prefixes(&r.file_path, ctx, memo).contains(name) && !is_dart_name_hidden(name, r, *at, ctx, memo) {
            return (type_dart_prefixed_head(name, first, r, ctx, memo, depth), 1);
        }
    }
    let named_constructor = matches!(keyword.as_str(), "const" | "new") && !*call && first.is_some_and(|f| f.call);
    (type_dart_head(&chain.head, r, ctx, memo, depth), usize::from(named_constructor))
}

/// The type a lookup of `DART_TYPE_ARGUMENT_LOOKUPS` hands back when nothing declared answers for the link: its one
/// type argument, unless the type the chain has reached declares the member (fork `name-matcher.ts:5691-5695`).
fn given_type(
    value: Option<&DartValue>,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<DartValue> {
    let [arg] = link.type_args.as_slice() else {
        return None;
    };
    if !link.call || !DART_TYPE_ARGUMENT_LOOKUPS.contains(&link.name.as_str()) {
        return None;
    }
    if value.is_some_and(|v| dart_link_declared(v, link, r, ctx, memo)) {
        return None;
    }
    dart_simple_type_name(arg).map(|type_name| DartValue { type_name, ..DartValue::default() })
}
