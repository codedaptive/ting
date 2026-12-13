use super::*;

/// In these languages a bare identifier is a free function only: methods need a receiver (fork `bareFnOnly`).
pub(super) fn bare_function_only(language: Language) -> bool {
    use shared_model::language::Language::*;
    matches!(
        language,
        Typescript | Tsx | Javascript | Jsx | Arkts | Cpp | Python | Php
    )
}

pub(super) fn by_position(pool: &[Node]) -> Option<&Node> {
    pool.iter()
        .reduce(|a, b| if a.start_line <= b.start_line { a } else { b })
}

pub(super) fn qualified_member(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let member = r.reference_name.rsplit("::").next()?;
    let scoped: Vec<Node> = ctx
        .get_nodes_by_name(member)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
        .filter(|n| same_language_family(n.language, r.language) && n.id != r.from_node_id)
        .filter(|n| {
            n.qualified_name == r.reference_name
                || n.qualified_name
                    .ends_with(&format!("::{}", r.reference_name))
        })
        .collect();
    let same_file: Vec<Node> = scoped
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if same_file.is_empty() && scoped.len() != 1 {
        return None;
    }
    let pool = if same_file.is_empty() {
        &scoped
    } else {
        &same_file
    };
    Some(ResolvedRef::new(
        r,
        &by_position(pool)?.id,
        0.9,
        ResolvedBy::FunctionRef,
    ))
}

/// A Go `pkg.Member` value: the exported non-method member the file's import `pkg` names in its project package
/// (`find_go_package_member`), kept only when it is the one node of its qualified name in its file, a function or
/// method, and not the registering node (fork `matchMemberFunctionRef`, `src/resolution/name-matcher.ts:296-329`).
/// `None` for a head that is no import and for a member that is missing, unexported or no function, with no
/// fall-through to a same-named function elsewhere. A member after a further dot (`pkg.T.M`) is no package member.
pub(super) fn go_package_function_ref(r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<ResolvedRef> {
    let (_, member) = r.reference_name.split_once('.')?;
    let import = go_ref_qualification(r, ctx, go).imported?;
    let found = find_go_package_member(member, &import, r, ctx, go)?;
    let pool: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&found.qualified_name)
        .into_iter()
        .filter(|n| n.file_path == found.file_path && same_language_family(n.language, r.language))
        .collect();
    match pool.as_slice() {
        [only] if matches!(only.kind, NodeKind::Function | NodeKind::Method) && only.id != r.from_node_id => {
            Some(ResolvedRef::new(r, &only.id, 0.9, ResolvedBy::FunctionRef))
        }
        _ => None,
    }
}
