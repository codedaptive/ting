//! `match_receiver`: the receiver step of a reference's name match.

use resolve_csharp_receiver::csharp_receiver;
use crate::go_receiver::go_receiver;
use resolve_written_receiver::is_browser_host_global;
use resolve_literal_holder::match_object_path_member;
use resolve_lua_receiver::match_lua_receiver;
use resolve_qualified::match_class_method;
use resolve_standard_methods::is_std_method_name;
use resolve_method_guesses::{match_method_call, receiver_name_guesses};
use resolve_class_calls::{match_new_receiver_call, objc_receiver_call, typed_receiver_call};
use resolve_receiver_words::{split_method_ref, split_ruby_method_ref};
use resolve_php_receiver::php_receiver;
use resolve_local_types::infer_local_receiver_type;
use crate::python_receiver_call::python_receiver_call;
use resolve_name_memo::ExactNameMemo;
use resolve_go_memo::GoMemo;
use resolve_python_attributes::match_python_factory_chain;
use resolve_swift_paths::SwiftMemo;
use resolve_vbnet::match_vb_typed_call;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The receiver step. Swift and Rust, whose exclusive receiver guards are ported, take `match_method_call`: its
/// typed-receiver step, then the receiver-name guesses (`receiver_name_guesses`, fork name-matcher.ts:25106-25546).
/// Pascal takes `match_method_call` too, the fork's `matchMethodCall` after its dotted chain (matches fork
/// name-matcher.ts:32932; the chain step, :32905, runs earlier in `match_reference`).
/// TypeScript, JavaScript, TSX and JSX first send a constructor receiver, a name starting `new ` and holding `().`, to
/// `match_new_receiver_call`, whose answer ends the receiver step (the fork's gate in `matchReference`,
/// :32915-32929, takes no later strategy; here exact name still runs after a `None` but no node carries such a name;
/// the fork's Java and C# branch, :31204-31206, is not ported). Their other calls: a dotted call on a browser host
/// object the file neither binds nor imports takes no receiver match (:24479); a dotted receiver typed by its
/// declaration decides when it can (`typed_receiver_call`), a no-target included; otherwise a receiver with no `.`
/// of its own naming an object-literal holder the call can see whose member the call reaches
/// (`match_object_path_member`, fork matchMethodCall :25082-25086, its answer taken only as an edge); otherwise
/// `match_class_method`, then the receiver-name guesses. ArkTS, Vue, Svelte and Astro take `object_literal_receiver`:
/// the browser host object's stop (Vue, Svelte and Astro only), then the object-literal holder's member, then
/// `match_class_method`; they take no constructor receiver, typed-receiver step or receiver-name guesses. Python takes `python_receiver_call` for a dotted call whose receiver is one name
/// (`kit.send`): a call the fork's driver drops as built-in (`str.join`, or `backend.write` with no class `Backend` and no imported
/// project module `backend`; index.ts:3780-3818) takes none of its steps and goes on to
/// `match_class_method`, the fork's way back for it (name-matcher.ts:28892) not being ported; else a local type read
/// decides as the typed-receiver step does; else a pytest fixture's class (:24639), a receiver naming an outside
/// module (no edge, :24648) and a module-level instance of the file (:24653-24656, an edge only when it reaches one
/// node). A receiver with a `.` of its own is not inferred locally (fork `pythonAttrReceiver`, :24503-24504): a call
/// the driver drops as built-in (its receiver's first segment, index.ts:1774-1777, :3780-3818) goes on to
/// `match_class_method`; else the attribute's type decides (`match_python_attr_call`, the fork's branch
/// :24985-25001), an edge or no edge. A Python call left open goes on to `match_class_method`, then the receiver-name
/// guesses, which refuse a call the driver drops as built-in. A Python name holding `().` (`Handler().execute`,
/// `make_client().send`) takes `match_python_factory_chain` alone, and its answer, an edge or none, ends the
/// receiver step, as the fork's gate (:32915-32929) returns for it on every outcome; the fork's store-accessor
/// fallback for it (`matchStoreAccessorChain`, :31144-31160, `get().m` and `getState().m`) is not ported.
/// Objective-C takes `objc_receiver_call` for a dotted call
/// (a local, parameter, ivar or property's class decides as the typed-receiver step does, a no-target included);
/// otherwise `match_class_method`, then the receiver-name guesses (the fork runs `matchMethodCall`'s strategies for it,
/// :32932, :25099-25546). CFML, CFScript and Dart take `typed_then_guesses` (the fork sends them through
/// `matchMethodCall`, :32931-32932): a dotted receiver typed by its declaration decides when it can
/// (`typed_receiver_call`, a no-target included), else `match_class_method`, then the receiver-name guesses. Lua and
/// Luau take the same steps in `match_lua_receiver`, which also splits the `receiver:method` call. Go takes
/// `go_receiver`: its typed steps, then `match_class_method` and the receiver-name guesses for a call they leave open
/// (a call through a standard-library package name is dropped by the driver before this step). PHP takes
/// `php_receiver` (the fork's `matchMethodCall`, :24374-25546, which has no `match_class_method` step for it): a
/// `this->prop.method` call through the property's type alone, a dotted call's declared receiver type, then the
/// receiver-name guesses, strategy 1 being `class_receiver_strategy` at 0.85. C# takes `csharp_receiver` (the fork's
/// `matchMethodCall`, which has no `match_class_method` step for it either): a dotted call's declared receiver type,
/// then the receiver-name guesses with C#'s rules, so a chained `Guard.Against.NullOrWhiteSpace` is guessed by the
/// method's name. VB.NET takes `match_vb_typed_call` for a dotted call, whose answer, an edge or none, decides when
/// it gives one (fork :24577-24585); any other call, or one it leaves open, takes the receiver-name guesses (the
/// fork's `matchMethodCall` strategies 1-3, :25106-25546, which have no `match_class_method` step for it). Kotlin
/// and Scala take `match_class_method`, then the receiver-name guesses (the fork runs `matchMethodCall`'s strategies
/// for every language, :32932, :25106-25546, with no reference-kind gate at its head, :24374-24420); a call through a receiver whose declared type
/// `match_jvm_receiver_call` reads was decided before this step, in `match_reference`. Ruby takes `ruby_receiver`:
/// the fork's `matchMethodCall` (:24374-25546) splits its name with a method that may end in `!` or `?`
/// (`split_ruby_method_ref`, :24400-24402); a dotted receiver typed by a local `x = Foo.new` decides when it can
/// (`typed_receiver_call`, a no-target included, its method looked up through the class's real ancestry,
/// :16366-16371); else the receiver-name guesses. The fork has no `match_class_method` step, and Ruby takes none: its
/// strategy 1 takes a class's class method first (:25151-25153), which `match_class_method`'s first-by-name pick
/// would pass over. Every other language, Razor among them, takes `match_class_method`. `go` is the run's Go memo and
/// `exact` the resolver's memo: the files and scans the receiver-name guesses read, and the Ruby scope reading the Ruby
/// typed step reads.
pub fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
    imports: &JsImportResolver,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift | Language::Rust => match_method_call(r, ctx, exact, swift, rust_binding_line, imports),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            if r.reference_name.starts_with("new ") && r.reference_name.contains("().") {
                return match_new_receiver_call(r, ctx, swift, imports);
            }
            match js_typed_receiver(r, ctx, swift, imports) {
                Some(answer) => answer,
                None => js_object_literal_call(r, ctx, imports)
                    .or_else(|| match_class_method(r, ctx))
                    .or_else(|| guesses(r, ctx, exact, imports)),
            }
        }
        Language::Arkts | Language::Vue | Language::Svelte | Language::Astro => object_literal_receiver(r, ctx, imports),
        Language::Python => python_receiver(r, ctx, exact, swift, imports),
        Language::Objc => match split_method_ref(&r.reference_name)
            .filter(|(_, _, dotted)| *dotted)
            .and_then(|(receiver, method, _)| objc_receiver_call(receiver, method, r, ctx, swift))
        {
            Some(answer) => answer,
            None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, exact, imports)),
        },
        Language::Cfml | Language::Cfscript | Language::Dart => typed_then_guesses(r, ctx, exact, swift, imports),
        Language::Lua | Language::Luau => match_lua_receiver(r, ctx, exact, swift, imports),
        Language::Go => go_receiver(r, ctx, exact, go, imports),
        Language::Pascal => match_method_call(r, ctx, exact, swift, None, imports),
        Language::Php => php_receiver(r, ctx, exact, swift, imports),
        Language::Csharp => csharp_receiver(r, ctx, exact, swift, imports),
        Language::Kotlin | Language::Scala => match_class_method(r, ctx).or_else(|| guesses(r, ctx, exact, imports)),
        Language::Ruby => ruby_receiver(r, ctx, exact, swift, imports),
        Language::Vbnet => match split_method_ref(&r.reference_name)
            .filter(|(_, _, dotted)| *dotted)
            .and_then(|(receiver, method, _)| {
                match_vb_typed_call(receiver, method, r, ctx, &|name| is_std_method_name(Language::Vbnet, name))
            }) {
            Some(answer) => answer,
            None => guesses(r, ctx, exact, imports),
        },
        _ => match_class_method(r, ctx),
    }
}

mod typed;
use typed::{typed_then_guesses, ruby_receiver, python_receiver, guesses};

mod javascript;
use javascript::{js_typed_receiver, object_literal_receiver, js_object_literal_call};

mod python;
use python::{python_typed_receiver};
