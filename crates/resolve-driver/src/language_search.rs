//! Join the run's memoized language rules to the common searches.

use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_exact::{match_by_exact_name, match_fuzzy};
use resolve_go_memo::GoMemo;
use resolve_language_api::{LanguageResolver, Searches};
use resolve_method_guesses::{
    capitalized_receiver_strategy, class_receiver_strategy, method_name_strategy, receiver_name_guesses,
};
use resolve_name_memo::ExactNameMemo;
use resolve_qualified::{match_by_file_path, match_by_qualified_name, match_class_method};
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;
use resolve_visibility::gate_language_match;
use resolve_written_receiver::is_collapsed_self_target;

/// Match one name with the caller's run caches. The registry borrows them without allocating or resetting them.
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let languages: &[&dyn LanguageResolver] = &[
        &resolve_php_receiver::PhpResolver { swift, exact },
        &resolve_csharp_receiver::CsharpResolver { swift, exact },
        &resolve_lua_receiver::LuaResolver,
        &resolve_jvm_receiver::JvmResolver { swift, exact },
        &resolve_dart_members::DartResolver { exact },
        &resolve_rust_receivers::RustResolver { rust, swift },
        &resolve_cfml::CfmlResolver(exact),
        &resolve_swift_labels::SwiftResolver(swift),
        &resolve_pascal_calls::PascalResolver,
        &resolve_ruby_scope::RubyResolver { memo: &exact.ruby },
        &resolve_vbnet::VbResolver,
        &resolve_objc::ObjcResolver { swift },
        &resolve_go_calls::GoResolver { go },
        &resolve_python_attributes::PythonResolver { swift, exact },
        &resolve_ts_fields::ScriptResolver { exact, swift, imports },
    ];
    let by_name = |name: &UnresolvedRef| match_by_exact_name(name, ctx, languages, exact, go);
    let fuzzy = |name: &UnresolvedRef| match_fuzzy(name, ctx, languages, go);
    let types = resolve_method_on_type::TypeSearch {
        memo: swift,
        resolver: languages.iter().copied().find(|l| l.languages().contains(&r.language)),
    };
    let qualified = || {
        match_by_file_path(r, ctx)
            .or_else(|| match_by_qualified_name(r, ctx, go))
            .or_else(|| resolve_method_on_type::match_chain(r, ctx, types, &|bare| {
                by_name(bare).or_else(|| fuzzy(bare))
            }))
    };
    let receiver = |rule: Option<&dyn LanguageResolver>, line, allow_fuzzy: bool| {
        let search = resolve_class_calls::ClassSearch {
            visible: &|n| resolve_visibility::is_lexically_reachable(n, r, ctx),
            supertypes: &|n| resolve_method_owners::declared_supertypes(n, ctx),
        };
        let searches = Searches {
            binding_line: line,
            class: &|| match_class_method(r, ctx),
            typed: &|owner, method| {
                resolve_local_types::typed_receiver_call(owner, method, r, ctx, swift, rule?)
            },
            guess: &|owner, method, dotted| {
                receiver_name_guesses(owner, method, dotted, r, ctx, &search, languages, rule?)
            },
            by_class: &|owner, method| class_receiver_strategy(owner, method, r, ctx, &search, rule?),
            capitalized: &|owner, method| capitalized_receiver_strategy(owner, method, r, ctx, &search, rule?),
            by_method: &|owner, method| method_name_strategy(owner, method, r, ctx, &search, languages, rule?),
        };
        resolve_receiver::match_receiver(r, ctx, rule, &searches, &|| by_name(r), &|| {
            allow_fuzzy.then(|| fuzzy(r)).flatten()
        })
    };
    resolve_matching::match_reference(r, ctx, languages, &qualified, &receiver, &|found| {
        gate_language_match(found, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx))
    })
}
