//! `match_fuzzy`: the last resort, one callable by the name alone.

use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use super::is_fuzzy_survivor::is_fuzzy_survivor;
use crate::name_match::dart_scope::dart_extension_decl;
use crate::name_match::exact_name_filters::is_cfml_method_in_scope;
use crate::name_match::method_call::rust_std_method_name;
use crate::name_match::ExactNameMemo;
use crate::objc::ObjcSite;
use crate::rust::call_shape::is_rust_call_target;
use crate::rust::call_shape::rust_call_shape;
use crate::rust::scope::is_rust_name_in_scope;
use crate::rust::types::rust_captures;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::call_shape::SwiftCallSite;
use ::resolve_base::types::is_case_insensitive_language;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Whether `n` may be what `r` names on the fuzzy path: a function, method or class (an `instantiates` never makes a
/// method), passing the Objective-C site filters (`ObjcSite`: C call syntax, sends to `self`/`super`, a source
/// file's own C types and globals) and the Swift one (`SwiftCallSite`); a value reference stays in its language family.
fn admits(
    n: &Node,
    r: &UnresolvedRef,
    objc: &ObjcSite,
    swift: &SwiftCallSite,
    ctx: &dyn ResolutionContext,
) -> bool {
    let value_ref = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References) | ReferenceKind::FunctionRef
    );
    let made = r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates);
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Method | NodeKind::Class
    ) && !(made && n.kind == NodeKind::Method)
        && objc.admits(n)
        && swift.admits(n, ctx)
        && (!value_ref || same_language_family(n.language, r.language))
}

/// Resolves by name as a last resort (fork `matchFuzzy`, name-matcher.ts:32087-32215, with Swift, Objective-C and
/// Rust filters): Rust's scope and original-source call shape filter candidates before unique-survivor selection. Of
/// the admitted candidates, the reference's own language's if it has any, else all. Exactly one is taken, at 0.5 when
/// it is in the reference's language family (`same_language_family`) and 0.3 outside it (:32205-32209), and only when
/// `is_fuzzy_survivor` takes it (the reference's file can name it and its scope reaches it).
///
/// Names match exactly for a case-sensitive language and ASCII case aside for PHP, Pascal, CFML/CFScript/CFQuery,
/// COBOL and VB.NET (`is_case_insensitive_language`; fork `CASE_INSENSITIVE_LANGUAGES` :4302, filter :32139): a Rust
/// `bytes` never names `Bytes`, a PHP `formatprice` names `FormatPrice`. A bare CFML/CFScript call keeps only the
/// methods `is_cfml_method_in_scope` admits (fork :32109, :32152): in a component, its own or its parents'. The fork's
/// other languages' filters (Go, Python, Java, Kotlin, Dart, Ruby, VB.NET, C#, Scala, PHP, R, Solidity, C++ and the
/// JS/TS guards) come with their features. The Dart unnamed-extension refusal (:32147) drops a candidate that is an
/// unnamed Dart `extension on X` (`dart_extension_decl`) before the own-language count; it tests the candidate, not the
/// reference, so it applies to every reference language that reaches this matcher. The caller (`match_reference`'s
/// `has_fuzzy_match`) lets Swift, Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and COBOL references reach this
/// matcher, so CFML, CFScript, CFQuery and COBOL references take the case fold and bare CFML and CFScript calls the
/// CFML filter.
pub(crate) fn match_fuzzy(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let objc = ObjcSite::read(r, ctx);
    let swift = SwiftCallSite::read(r, ctx);
    let rust_bare = r.language == Language::Rust
        && rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
    let shape = rust_call_shape(r, ctx);
    let named = if is_case_insensitive_language(r.language) {
        ctx.shared_nodes_by_lower_name(&r.reference_name)
    } else {
        ctx.shared_nodes_by_name(&r.reference_name)
    };
    let cfml_bare = matches!(r.language, Language::Cfml | Language::Cfscript)
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
    let cfml_scope = cfml_bare.then(|| is_cfml_method_in_scope(r, ctx, exact));
    let admitted: Vec<&Node> = named
        .iter()
        .filter(|n| admits(n, r, &objc, &swift, ctx))
        .filter(|n| n.kind != NodeKind::Method || cfml_scope.as_ref().is_none_or(|in_scope| in_scope(n)))
        .filter(|n| !rust_bare || is_rust_name_in_scope(n, r, RustCx { ctx, memo: rust }))
        .filter(|n| is_rust_call_target(n, shape.as_ref(), rust_std_method_name(&n.name)))
        .filter(|n| dart_extension_decl(n, ctx, exact) != Some(false))
        .collect();
    let own = admitted.iter().filter(|n| n.language == r.language).count();
    let mut pool = admitted
        .iter()
        .filter(|n| own == 0 || n.language == r.language);
    let (Some(only), None) = (pool.next(), pool.next()) else {
        return None;
    };
    if !is_fuzzy_survivor(only, r, ctx, rust, exact, go) {
        return None;
    }
    let confidence = if same_language_family(only.language, r.language) {
        0.5
    } else {
        0.3
    };
    Some(ResolvedRef::new(r, &only.id, confidence, ResolvedBy::Fuzzy))
}
