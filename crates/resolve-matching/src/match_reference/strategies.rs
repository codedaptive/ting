use super::*;

pub(super) fn match_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Rust => match_scoped_call_chain(r, ctx, swift),
        // Fork name-matcher.ts:32891-32906, strategy 1d (its list also has C# and Dart, not routed here):
        // Objective-C's `[[X alloc] init]` is `X.alloc().init`; Java's `JavaFile.builder().build`, Kotlin's
        // `Session.open().close`, Pascal's `TFoo.Create().Run`; Go's `New().Method` has its own branch below.
        Language::Swift
        | Language::Objc
        | Language::Java
        | Language::Kotlin
        | Language::Scala
        | Language::Pascal => match_dotted_call_chain(r, ctx, swift),
        Language::Go => match_go_dotted_call_chain(r, ctx, swift, rust, exact, go),
        _ => None,
    }
}

/// The languages that take the unique-name last resort. The fork runs `matchFuzzy` for every language (step 4,
/// name-matcher.ts:32939-32941); the port admits those whose own fork fuzzy filters are ported: Swift, Objective-C and
/// Rust, and CFML, CFScript, CFQuery, Lua, Luau and COBOL. Ported for them: the case fold (:32139), the Dart
/// unnamed-extension refusal (:32147), the bare CFML call's component scope (:32152) and the Objective-C file-local
/// refusal (:32160).
pub(super) fn has_fuzzy_match(language: Language) -> bool {
    matches!(
        language,
        Language::Swift
            | Language::Objc
            | Language::Rust
            | Language::Cfml
            | Language::Cfscript
            | Language::Cfquery
            | Language::Lua
            | Language::Luau
            | Language::Cobol
    )
}

/// A match on the caller itself for a call recorded by its bare name but written on something other than the
/// caller's own object (fork `isCollapsedNonRecursion`, `name-matcher.ts:4423-4427`, applied at :32275). In the JS
/// family a single `this.<field>` link whose field the caller's class declares with its own type is recursion and
/// keeps the caller (`is_collapsed_self_recursion`, :4429-4445, gate :4426); a JS `self` the file uses only as the
/// global object is another receiver (`globalThis.self`, :4352).
pub(super) fn is_collapsed_self_target(found: &ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    found.target_node_id == r.from_node_id
        && bare_call_receiver(r, ctx).is_some_and(|written| {
            written.receiver != "self"
                && !(is_js_family(r.language) && is_collapsed_self_recursion(&written.links, r, ctx))
        })
}

/// The decided answer for a Go name whose receiver, the part before its last `.`, holds a `.` of its own: the field
/// chain's (`go_field_chain_call`, fork name-matcher.ts:24939-24942) when the receiver is words and dots, else none
/// (`r.Context().Exec`: the fork's `dotMatch` rejects it, :24462-24469, and no node is named the whole dotted name).
/// `None`, leaving the reference open, for any other name.
pub(super) fn decide_go_chain_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<Option<ResolvedRef>> {
    let (receiver, _) = r.reference_name.rsplit_once('.')?;
    if r.language != Language::Go || !receiver.contains('.') {
        return None;
    }
    Some(match split_method_ref(&r.reference_name) {
        Some((receiver, method, true)) => go_field_chain_call(receiver, method, r, ctx, go),
        _ => None,
    })
}
