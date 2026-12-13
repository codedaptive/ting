//! `method_name_strategy`: a member call guessed by its method's name.

use resolve_lua::is_lua_library_call;
use resolve_standard_methods::go_std_method_name;
use crate::is_foreign_receiver_self_loop::is_foreign_receiver_self_loop;
use resolve_standard_methods::is_std_method_name;
use resolve_standard_methods::is_swift_std_name_kept;
use crate::is_unnamed_test_double::is_unnamed_test_double;
use resolve_class_calls::js_file_assigns_member;
use crate::method_name_candidates::method_name_candidates;
use crate::objc_lone_guess_allowed::objc_lone_guess_allowed;
use crate::php_lone_guess_allowed::php_lone_guess_allowed;
use resolve_method_owners::receiver_link;
use resolve_method_owners::receiver_names_owner;
use resolve_method_owners::receiver_word_guess;
use crate::untyped_lone_guess_allowed::untyped_lone_guess_allowed;
use resolve_javascript::is_js_family;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

fn guess(r: &UnresolvedRef, target: &Node, confidence: f64) -> ResolvedRef {
    let mut m = ResolvedRef::new(r, &target.id, confidence, ResolvedBy::InstanceMethod);
    m.by_name = true;
    m
}

/// Strategy 3 of the fork's `matchMethodCall` (name-matcher.ts:25314-25542), after the typed and class strategies had
/// their chance: the one method of the name (`method_name_candidates`) when nothing narrowed or scoped the set
/// (`is_lone_guess`) and the receiver is no untyped Python attribute chain (`self.a.b.go`, a receiver with a `.`;
/// :25407): 0.7, instance-method, by name. Among several, or one left after the lexical scope ruled others out or
/// called through such a chain, the receiver-word score's pick (`receiver_word_guess`): 0.65. Both read the
/// standard-library method names as the fork's `isStdMethodName` does (:25429, :25474): Go's from
/// `go_std_method_name`, since `is_std_method_name` does not answer for Go; the other languages' from
/// `is_std_method_name` (C#'s `ToString`, `Add` and `FirstOrDefault` among them). The fork's untyped-receiver
/// languages (:25432-25435), Objective-C, CFML, PHP and Ruby, are gated here, and a Lua or Luau library call is no
/// lone guess (:25421). A Ruby method ending in `!` or `?` called through a receiver whose link (`receiver_link`)
/// starts lowercase or with `_` takes no receiver-word guess among several (:25446-25456): `options.key?` on a Hash
/// is no project `key?`, while a constant receiver (`MarshalWithFallback.dumped?`) still names its owner. Its C++
/// namespace rules come with C++.
pub fn method_name_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (targets, narrowed, scoped_out) = method_name_candidates(receiver, method, r, ctx, exact, imports)?;
    let python_chain = r.language == Language::Python && receiver.contains('.');
    let own_receiver = matches!(receiver, "self" | "Self" | "this" | "base");
    let std_name = !own_receiver
        && match r.language {
            Language::Go => go_std_method_name(method),
            language => is_std_method_name(language, method),
        };
    if let [only] = targets.as_slice() {
        if !narrowed && !scoped_out && !python_chain && is_lone_guess(only, receiver, method, std_name, r, ctx) {
            return (!is_foreign_receiver_self_loop(only, receiver, r, ctx, exact)).then(|| guess(r, only, 0.7));
        }
    }
    let several = targets.len() > 1 || (targets.len() == 1 && (scoped_out || python_chain) && !narrowed);
    if !several || is_ruby_bang_or_predicate(receiver, method, r.language) {
        return None;
    }
    receiver_word_guess(targets, receiver, std_name, python_chain, r, ctx).map(|best| guess(r, &best, 0.65))
}

/// Whether the one method of the name may be guessed (name-matcher.ts:25415-25435): it is of the reference's
/// language; for the JS family, the calling file does not assign a function member of that name itself when the
/// method is elsewhere (`js_file_assigns_member`: the bundle's own `Sha256.prototype.update`); it is no unnamed test
/// double's; a Lua or Luau call is no library's (`is_lua_library_call`, :25421: `string.find`, `s:find`); it is not
/// a standard-library name (`sorted`, `map`, `setdefault`) on a receiver other than `self`, `Self`, `this` or `base`
/// that does not name its owner, unless a Swift member of an outside type the
/// project extends fits the call's labels (`is_swift_std_name_kept`: `xs.sorted(limit: 1)`); an Objective-C
/// receiver, which nothing types, is the sender itself, named after the owner or of a type that reaches it
/// (`objc_lone_guess_allowed`, :25432-25434); a CFML, CFScript or Ruby receiver, which nothing types either, is the
/// sender itself or, read whole, named after the owner (`untyped_lone_guess_allowed`, :25432-25435); and a PHP
/// receiver is the sender itself, named after the owner or after a class that reaches it (`php_lone_guess_allowed`,
/// :25432-25435).
fn is_lone_guess(
    only: &Node,
    receiver: &str,
    method: &str,
    std_name: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    only.language == r.language
        && !(is_js_family(r.language)
            && only.file_path != r.file_path
            && js_file_assigns_member(&r.file_path, method, ctx))
        && !is_unnamed_test_double(only, receiver, r, ctx)
        && !(matches!(r.language, Language::Lua | Language::Luau) && is_lua_library_call(receiver, method, r, only))
        && !(std_name && !receiver_names_owner(receiver_link(receiver), only, ctx) && !is_swift_std_name_kept(only, r, ctx))
        && (r.language != Language::Objc || objc_lone_guess_allowed(receiver, only, ctx))
        && (!matches!(r.language, Language::Cfml | Language::Cfscript | Language::Ruby)
            || untyped_lone_guess_allowed(receiver, only))
        && (r.language != Language::Php || php_lone_guess_allowed(receiver, only, ctx))
}

/// The fork's `rubyBangOrPredicate` (:25455): a Ruby method ending in `!` or `?` on a receiver whose link starts with
/// a lowercase letter or `_`.
fn is_ruby_bang_or_predicate(receiver: &str, method: &str, language: Language) -> bool {
    language == Language::Ruby
        && method.ends_with(['!', '?'])
        && receiver_link(receiver).starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
}
