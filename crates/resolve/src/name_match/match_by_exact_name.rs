//! `match_by_exact_name`: resolve a reference by the name alone.

use super::ambiguous_name_ceiling::AMBIGUOUS_NAME_CEILING;
use super::dart_scope::dart_rank;
use super::enclosing_scope::match_enclosing_scope_member;
use crate::js::is_js_super_call_site;
use super::exact_name_confidence::exact_name_confidence;
use super::exact_name_filters::{exact_name_filter, objc_declared_type_pool};
use super::exact_name_filters::{is_cross_file_reachable, is_sealed_module};
use super::exact_name_filters::is_python_import_alias;
use super::exact_name_memo::ExactNameMemo;
use super::find_best_match::find_best_match;
use super::method_call::rust_std_method_name;
use super::ruby_scope::{is_ruby_bare_call, ruby_methods_of_caller_kind};
use super::visibility::{is_go_name_visible, is_lexically_reachable};
use ::resolve_base::context::ResolutionContext;
use crate::objc::ObjcSite;
use crate::rust::call_shape::is_rust_call_target;
use crate::rust::call_shape::rust_call_shape;
use crate::rust::scope::is_rust_name_in_scope;
use crate::rust::types::rust_captures;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::call_shape::SwiftCallSite;
use ::resolve_base::types::is_importable_kind;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::is_supertype_target;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Whether `n` may be named by `r` on its name alone. `import` nodes are statements, never definitions; value
/// references stay in the language family; an inheritance reference needs a type that can be inherited; an `imports`
/// reference never targets a member. The `imports` reference's sealed-module rule is a candidate filter in
/// `match_by_exact_name`, since it reads the file.
fn eligible(n: &Node, r: &UnresolvedRef) -> bool {
    let value_ref = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References) | ReferenceKind::FunctionRef
    );
    let import_ref = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports);
    n.kind != NodeKind::Import
        && (!value_ref || same_language_family(n.language, r.language))
        && (!is_inheritance_ref(r) || is_supertype_target(n))
        && (!import_ref || is_importable_kind(n.kind))
}

/// Picks among several candidates. A member of the caller's own class, or what it inherits or is nested in
/// (`match_enclosing_scope_member`; not for a TS/JS `super` call, which the driver's `match_js_super_call` answers
/// first and which reaches here only when that step cannot place it, fork `:14714-14730`), answers at 0.9, or narrows
/// the pool to its overloads; then the ceiling and `find_best_match` on the pool, weighed over all `candidates`. A
/// winner `r`'s file cannot name (`is_cross_file_reachable`, fork `:14743-14745`) leaves `r` unresolved: no runner-up
/// takes its place. The enclosing member's answer is not checked, as in the fork.
fn pick_among(
    r: &UnresolvedRef,
    candidates: &[&Node],
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> Option<ResolvedRef> {
    let member = (!is_js_super_call_site(r, ctx)).then(|| match_enclosing_scope_member(r, candidates, ctx));
    let pool: Vec<&Node> = match member.flatten() {
        Some(m) => {
            let overloads: Vec<&Node> = candidates
                .iter()
                .copied()
                .filter(|c| c.qualified_name == m.qualified_name && c.file_path == m.file_path)
                .collect();
            if overloads.len() <= 1 {
                return Some(ResolvedRef::new(r, &m.id, 0.9, ResolvedBy::ExactMatch));
            }
            overloads
        }
        None => candidates.to_vec(),
    };
    if pool.len() > AMBIGUOUS_NAME_CEILING {
        return None;
    }
    let best = find_best_match(r, &pool).filter(|b| is_cross_file_reachable(b, r, ctx, exact))?;
    Some(ResolvedRef::new(r, &best.id, exact_name_confidence(best, r, candidates, ctx), ResolvedBy::ExactMatch))
}

/// Resolves by exact name (fork `matchByExactName`: the language-neutral part, Objective-C's site filters, `ObjcSite`,
/// and Swift's, `SwiftCallSite`, which also keeps a bare call's nearest members): one candidate gets 0.9 (0.5 from
/// another language family, `same_language_family`) when `r`'s file can name it (`is_cross_file_reachable`, fork
/// `:14703-14704`; a sealed module's or an unexported ES-module binding is not, nor a required JSON file as a callee,
/// and the reference is then unresolved); among several, the caller's own class member, inherited or enclosing one wins
/// at 0.9, or keeps only its overloads (`pick_among`, fork `:14700-14745`); the rest are ranked by `find_best_match`
/// (C, C++ and Objective-C count as one language, `same_ranking_language`; a candidate in another language is skipped
/// only when one ranks with the reference's own language), with 0.9 for a decisive same-file match, 0.8 for the
/// uniquely closest copy, 0.7 for a near directory and 0.4 otherwise (`exact_name_confidence`). Above the ambiguity
/// ceiling nothing is picked. A bare Rust name keeps only the candidates in scope where it is written
/// (`is_rust_name_in_scope`, `rust` memo): the crate's own `pub(crate) type Result` then wins over a private namesake
/// in another module. Every language but C and C++ drops lexically unreachable candidates, so a nested function cannot
/// capture a bare call from outside its body; a Go candidate must be visible from the reference's file
/// (`is_go_name_visible`, fork `name-matcher.ts:14667-14670`, package clauses in the `go` memo). Rust's source shape
/// filters: bare calls reject methods; std-named chain methods need `self`/`Self` or a receiver sharing the owner's
/// word. The other filters are `exact_name_filter`'s: C/C++ macro calls, receiver-less JS-family and Go calls, bare
/// PHP, R and Lua calls, Java, Scala, Ruby, Dart and C# (with Razor's type arity) scope, bare Python calls (no method, and no
/// other file's node the calling file imports from outside or binds itself) and receiver-less JS-family calls to a name
/// the calling file binds itself (no other file's node), reading files through the `exact` memo. Then the type an
/// Objective-C struct member or alias is declared with keeps only type kinds, preferring its own header
/// (`objc_declared_type_pool`, fork `:14584`, `:14693`); a Dart bare call or plain type name its own library's
/// declarations over imported namesakes, and a bare call its nearest members (`dart_rank`, fork
/// `name-matcher.ts:14688-14689`); a bare Ruby call, of a class's instance and class method of one name, the one of
/// its caller's kind (`ruby_methods_of_caller_kind`, fork `:14692`). An `imports` reference keeps only a candidate in its own file, outside the ESM
/// family or in a file that is no sealed module (`is_sealed_module`, fork `:14681-14683`).
pub fn match_by_exact_name(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &crate::driver::go::GoMemo,
) -> Option<ResolvedRef> {
    if is_python_import_alias(r, ctx, exact) {
        return None;
    }
    let objc = ObjcSite::read(r, ctx);
    let swift = SwiftCallSite::read(r, ctx);
    let rust_bare = r.language == Language::Rust
        && rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
    let shape = rust_call_shape(r, ctx);
    let in_scope = |n: &Node| !rust_bare || is_rust_name_in_scope(n, r, RustCx { ctx, memo: rust });
    let same_name = ctx.shared_nodes_by_name(&r.reference_name);
    let by_language = exact_name_filter(r, ctx, &same_name, exact);
    let import_ref = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports);
    let nodes: Vec<Node> = same_name
        .iter()
        .filter(|n| eligible(n, r))
        .filter(|n| objc.admits(n))
        .filter(|n| swift.admits(n, ctx))
        .filter(|n| in_scope(n))
        .filter(|n| by_language(n))
        .filter(|n| is_rust_call_target(n, shape.as_ref(), rust_std_method_name(&n.name)))
        // Fork `name-matcher.ts:14655-14656`: nested locals are reachable only from inside their container, in every
        // language (C and C++ exempt: `lexical_scope_of` is skipped and `local_declaration_scope` gives no scope).
        .filter(|n| is_lexically_reachable(n, r, ctx))
        .filter(|n| n.language != Language::Go || is_go_name_visible(n, r, ctx, go))
        .filter(|n| !import_ref || n.file_path == r.file_path || !is_sealed_module(n, ctx, exact))
        .cloned()
        .collect();
    let nodes = dart_rank(swift.nearest(objc_declared_type_pool(r, nodes)), r, ctx, exact);
    let nodes = if is_ruby_bare_call(r) { ruby_methods_of_caller_kind(nodes, r, ctx) } else { nodes };
    let candidates: Vec<&Node> = nodes.iter().collect();
    match candidates.as_slice() {
        [] => None,
        [only] if !is_cross_file_reachable(only, r, ctx, exact) => None,
        [only] => {
            // Fork `name-matcher.ts:14702-14710`: half confidence only across language families (`sameLanguageFamily`).
            let by_language = if !same_language_family(only.language, r.language) {
                0.5
            } else {
                0.9
            };
            Some(ResolvedRef::new(
                r,
                &only.id,
                by_language,
                ResolvedBy::ExactMatch,
            ))
        }
        many => pick_among(r, many, ctx, exact),
    }
}
