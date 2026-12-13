//! `exact_name_filter`: the per-language candidate filters of exact-name matching, as one predicate.

use std::cell::OnceCell;

use resolve_csharp_visibility::csharp_exact_name_filter;
use resolve_dart_scope::dart_exact_name_filter;
use resolve_java_scope::java_exact_name_filter;
use resolve_ruby_scope::ruby_exact_name_filter;
use resolve_scala_scope::scala_exact_name_filter;
use resolve_name_memo::ExactNameMemo;
use crate::cfml_exact_name_filter::cfml_exact_name_filter;
use crate::dotnet_type_position_filter::dotnet_type_position_filter;
use crate::is_bare_php_call::is_bare_php_call;
use crate::is_bare_r_call::is_bare_r_call;
use crate::is_define_constant::is_define_constant;
use resolve_javascript::is_js_family;
use resolve_js_bindings::is_js_locally_bound;
use resolve_js_bindings::is_receiver_less_call;
use crate::php_exact_name_filter::php_exact_name_filter;
use resolve_python_filter::python_exact_name_filter;
use resolve_syntax::TYPE_MEMBER_KINDS;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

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
            Language::Lua | Language::Luau if is_lua_name(&r.reference_name) => Self::NoMethod,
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

/// The fork's `^[A-Za-z_]\w*$`.
fn is_lua_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The candidates `r` may keep in exact-name matching by its language's rules: the call-shape kind rules above, and
/// the Java, Scala, Dart and C# (with Razor's type arity) scope filters, the C# and VB.NET type-position rule (no
/// member where a type is written, `dotnet_type_position_filter`, fork `14546`, `14609`), Ruby's bare-call class scope
/// (a method only of the ancestry of the class whose body holds the call, `ruby_exact_name_filter`, fork `14557`,
/// `14589`), Python's bare-call filter
/// (`python_exact_name_filter`, fork `name-matcher.ts:14549`, `14606`) and CFML's bare-call component scope
/// (`cfml_exact_name_filter`, fork `14558`, `14590`), PHP's `$this`/`self`/`static`/`parent` call scope
/// (`php_exact_name_filter`, fork `14573`, `14605`), and the JS-family local-binding rule: a receiver-less JS-family
/// call to a name its own file binds (`is_js_locally_bound`) keeps no candidate in another file (fork `14684-14686`).
///
/// Every per-reference fact (the define namesake, the source line, whether a Python or JS call is bare) is read here,
/// once. Python's import and binding facts, CFML's receiver and extends chain and whether the JS file binds the name
/// are worked out on the first candidate that needs them. The returned predicate judges each candidate on those
/// facts. Files are read through `memo`, the resolver's, so each is read once per resolver; Ruby's scope reading is
/// kept in its `ruby` memo.
///
/// `same_name` is every node named like `r`, before any filter: the caller passes `ctx.shared_nodes_by_name` of
/// `r`'s name. It is the fork's `sameName` (`name-matcher.ts:14536-14538`) without that line's narrowing to the
/// file's inner-scope shadows for a call to an out-of-repo binding.
///
/// Python's filter covers bare calls only: a call through a receiver chain (`a.b.name(`, the fork's chained branch,
/// `4671-4683`) and `self.name(` / `cls.name(` get no Python filter.
pub fn exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    same_name: &[Node],
    memo: &'a ExactNameMemo,
) -> impl Fn(&Node) -> bool + 'a {
    let bare_js = is_js_family(r.language) && is_receiver_less_call(r, ctx, memo);
    let kinds = KindRule::of(r, ctx, same_name, memo, bare_js);
    let locally_bound = OnceCell::new();
    let shadowed = move |n: &Node| {
        bare_js
            && n.file_path != r.file_path
            && *locally_bound.get_or_init(|| is_js_locally_bound(&r.reference_name, &r.file_path, ctx, memo))
    };
    let by_language: Vec<_> = [
        java_exact_name_filter(r, ctx, memo),
        scala_exact_name_filter(r, ctx, memo),
        ruby_exact_name_filter(r, ctx, &memo.ruby),
        dart_exact_name_filter(r, ctx, memo),
        csharp_exact_name_filter(r, ctx, memo),
        dotnet_type_position_filter(r, ctx, memo),
        python_exact_name_filter(r, ctx, memo),
        cfml_exact_name_filter(r, ctx, memo),
        php_exact_name_filter(r, ctx, memo),
    ]
    .into_iter()
    .flatten()
    .collect();
    move |n: &Node| kinds.admits(n.kind) && by_language.iter().all(|admits| admits(n)) && !shadowed(n)
}
