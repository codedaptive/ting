//! `exact_name_filter`: the per-language candidate filters of exact-name matching, as one predicate.

use resolve_name_memo::ExactNameMemo;
use crate::dotnet_type_position_filter::dotnet_type_position_filter;
use crate::is_bare_php_call::is_bare_php_call;
use crate::is_bare_r_call::is_bare_r_call;
use crate::is_define_constant::is_define_constant;
use resolve_call_syntax::is_js_family;
use resolve_name_memo::is_receiver_less_call;
use resolve_syntax::TYPE_MEMBER_KINDS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// Which candidate kinds a call's written shape leaves (fork `name-matcher.ts:14501-14505`, `14608`, `14621-14629`).
/// A language has at most one of them, so at most one applies to a reference.
#[derive(Clone, Copy)]
enum KindRule {
    Any,
    /// A C/C++ call named like a project `#define`: an expansion or a call, never a type (`14539-14545`, `14608`).
    FunctionOrMethod,
    /// A receiver-less JS-family or Go call, or a bare R call, reaches no member of a type (`14501-14502`,
    /// `14621-14625`; R's `isBareRCall`, `4500-4507`).
    NoTypeMember,
    /// A bare PHP call is a function call (`14504`, `14626-14627`).
    Function,
    /// A bare Lua/Luau call reaches no table method (`14505`, `14628-14629`).
    NoMethod,
}

impl KindRule {
    /// The rule for `r`, read once per reference; `same_name` is every node named like it, before any filter, and
    /// `bare_js` whether `r` is a receiver-less JS-family call (fork `isBareJsCall`, `name-matcher.ts:4447-4449`).
    fn of(
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        same_name: &[Node],
        memo: &ExactNameMemo,
        bare_js: bool,
    ) -> Self {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
            return Self::Any;
        }
        match r.language {
            Language::C | Language::Cpp if same_name.iter().any(is_define_constant) => Self::FunctionOrMethod,
            Language::Php if is_bare_php_call(r, ctx, memo) => Self::Function,
            Language::Lua | Language::Luau if resolve_base_text::is_ascii_identifier(&r.reference_name) => Self::NoMethod,
            Language::R if is_bare_r_call(r, ctx, memo) => Self::NoTypeMember,
            Language::Go if is_receiver_less_call(r, ctx, memo) => Self::NoTypeMember,
            _ if bare_js => Self::NoTypeMember,
            _ => Self::Any,
        }
    }

    fn admits(self, kind: NodeKind) -> bool {
        match self {
            Self::Any => true,
            Self::FunctionOrMethod => matches!(kind, NodeKind::Function | NodeKind::Method),
            // Fork `TYPE_MEMBER_KINDS` (`name-matcher.ts:13672`).
            Self::NoTypeMember => !TYPE_MEMBER_KINDS.contains(&kind),
            Self::Function => kind == NodeKind::Function,
            Self::NoMethod => kind != NodeKind::Method,
        }
    }
}


/// Apply common call-shape restrictions and .NET type positions.
/// The selected language resolver separately checks its declarations in scope.
pub fn exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    same_name: &[Node],
    memo: &'a ExactNameMemo,
) -> impl Fn(&Node) -> bool + 'a {
    let bare_js = is_js_family(r.language) && is_receiver_less_call(r, ctx, memo);
    let kinds = KindRule::of(r, ctx, same_name, memo, bare_js);
    let position = dotnet_type_position_filter(r, ctx, memo);
    move |n: &Node| kinds.admits(n.kind) && position.as_ref().is_none_or(|admits| admits(n))
}
