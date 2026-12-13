//! `match_fuzzy`: the last resort, one callable by the name alone.

use resolve_base_model::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use crate::is_fuzzy_survivor::is_fuzzy_survivor;
use resolve_base_model::types::is_case_insensitive_language;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// Whether `n` may be what `r` names on the fuzzy path: a function, method or class (an `instantiates` never makes a
/// method), passing the Objective-C site filters (`ObjcSite`: C call syntax, sends to `self`/`super`, a source
/// file's own C types and globals) and the Swift one (`SwiftCallSite`); a value reference stays in its language family.
fn admits(
    n: &Node,
    r: &UnresolvedRef,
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
pub fn match_fuzzy(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    languages: &[&dyn resolve_language_api::LanguageResolver],
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let rules = languages.iter().find(|l| l.languages().contains(&r.language))
        .map(|l| l.name_rules(r, ctx, true)).unwrap_or_default();
    let named = if is_case_insensitive_language(r.language) {
        ctx.shared_nodes_by_lower_name(&r.reference_name)
    } else {
        ctx.shared_nodes_by_name(&r.reference_name)
    };
    let admitted: Vec<&Node> = named
        .iter()
        .filter(|n| admits(n, r))
        .filter(|n| r.language == Language::Objc || !resolve_visibility::is_objc_file_local_elsewhere(n, r))
        .filter(|n| rules.admits.as_ref().is_none_or(|admits| admits(n)))
        .filter(|n| languages.iter().find(|l| l.languages().contains(&n.language))
            .is_none_or(|l| l.fuzzy_target(n, ctx)))
        .collect();
    let own = admitted.iter().filter(|n| n.language == r.language).count();
    let mut pool = admitted
        .iter()
        .filter(|n| own == 0 || n.language == r.language);
    let (Some(only), None) = (pool.next(), pool.next()) else {
        return None;
    };
    if !is_fuzzy_survivor(only, r, ctx, languages, go) {
        return None;
    }
    let confidence = if same_language_family(only.language, r.language) {
        0.5
    } else {
        0.3
    };
    Some(ResolvedRef::new(r, &only.id, confidence, ResolvedBy::Fuzzy))
}
