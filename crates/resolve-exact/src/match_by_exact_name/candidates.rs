use super::*;

/// Whether `n` may be named by `r` on its name alone. `import` nodes are statements, never definitions; value
/// references stay in the language family; an inheritance reference needs a type that can be inherited; an `imports`
/// reference never targets a member. The `imports` reference's sealed-module rule is a candidate filter in
/// `match_by_exact_name`, since it reads the file.
pub(super) fn eligible(n: &Node, r: &UnresolvedRef) -> bool {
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
pub(super) fn pick_among(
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
