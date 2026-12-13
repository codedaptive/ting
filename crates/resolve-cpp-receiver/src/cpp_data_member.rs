//! `cpp_data_member`: the data member a C++ class, or one of its bases, declares under a name.

use std::collections::HashSet;

use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_templates::is_cpp_class;
use resolve_cpp_overloads::cpp_code_lines;
use resolve_cpp_overloads::cpp_declarator_type;
use crate::cpp_receiver_decl::CppReceiverDecl;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// How many base classes deep a data member is looked for (fork `cppInheritedDataMember`'s `depth >= 4`,
/// name-matcher.ts:17559).
const MAX_BASE_DEPTH: usize = 4;

/// The data member `name` as the class declaration `cls` writes it on its own lines, comments blanked: not on a line
/// of a function or class nested in it, whose locals and members are not `cls`'s (fork `cppDataMemberIn` and
/// `cppNestedSpans`, name-matcher.ts:17396-17450 and 17513-17526).
fn declared_in(cls: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<CppReceiverDecl> {
    let lines = cpp_code_lines(&cls.file_path, ctx)?;
    let nested: Vec<(u32, u32)> = ctx
        .get_nodes_in_file(&cls.file_path)
        .iter()
        .filter(|n| n.id != cls.id && n.start_line >= cls.start_line && n.end_line <= cls.end_line)
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method) || is_cpp_class(n))
        .map(|n| (n.start_line, n.end_line))
        .collect();
    let (written, pointer) = (cls.start_line..=cls.end_line)
        .filter(|at| !nested.iter().any(|(start, end)| (start..=end).contains(&at)))
        .filter_map(|at| lines.get((at as usize).checked_sub(1)?))
        .find_map(|line| cpp_declarator_type(line, name).filter(|(written, _)| written != "auto"))?;
    Some(CppReceiverDecl {
        written,
        pointer,
        scope: cls.qualified_name.clone(),
        holder_id: cls.id.clone(),
        initializer: None,
        callers: true,
    })
}

fn inherited(
    owner: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
    depth: usize,
    seen: &mut HashSet<String>,
) -> Option<CppReceiverDecl> {
    let own = ctx
        .get_nodes_by_qualified_name(owner)
        .iter()
        .filter(|n| is_cpp_class(n))
        .find_map(|cls| declared_in(cls, name, ctx));
    if own.is_some() || depth >= MAX_BASE_DEPTH {
        return own;
    }
    seen.insert(owner.to_owned());
    for base in bases.bases(owner, ctx).iter() {
        if seen.contains(base) {
            continue;
        }
        if let Some(found) = inherited(base, name, ctx, bases, depth + 1, seen) {
            return Some(found);
        }
    }
    None
}

/// The data member `name` of the C++ class `owner` as a class body writes it: the first line of one of `owner`'s
/// declarations, outside the functions and classes nested in it, that declares `name` with a type other than `auto`;
/// else the same in its bases, depth first, at most `MAX_BASE_DEPTH` deep and each class once. The decl's scope and
/// holder are the declaring class's, and it is the caller's own (`callers`). None when none declares it (fork
/// `cppCallersMember`, `cppInheritedDataMember` and `cppDataMemberIn`, name-matcher.ts:17396-17450 and 17540-17567).
/// The fork's rules for a base depending on template parameters, `using` declarations, declarations begun on the
/// line above, parenthesised parameters and anonymous unions are not ported.
pub(crate) fn cpp_data_member(
    owner: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
) -> Option<CppReceiverDecl> {
    inherited(owner, name, ctx, bases, 0, &mut HashSet::new())
}
