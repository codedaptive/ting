//! `cpp_method_of`: a C++ class's method of one name, its own or the nearest base's.

use std::cmp::Ordering;
use std::collections::HashSet;

use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_overloads::cpp_overload_for;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// How many base classes deep a method is looked for (fork `cppMethodOf`'s `depth >= 4`, name-matcher.ts:18696).
const MAX_BASE_DEPTH: usize = 4;

/// Of two of one method's nodes, the one picked first: in the call's `file`, then a definition (a signature not
/// ending in `;`) before a declaration, then the earlier file path and start line.
fn pick_order(a: &Node, b: &Node, file: &str) -> Ordering {
    let key = |n: &Node| {
        let declaration = n.signature.as_deref().is_some_and(|s| s.trim_end().ends_with(';'));
        (n.file_path != file, declaration)
    };
    key(a)
        .cmp(&key(b))
        .then_with(|| a.file_path.cmp(&b.file_path))
        .then_with(|| a.start_line.cmp(&b.start_line))
}

/// `cls`'s own C or C++ method `name`: of its nodes, the first by `pick_order` for a chained call (`inner(…).name(…)`,
/// whose arguments at the reference's position are the inner call's), else the one the call's arguments fit
/// (`cpp_overload_for`) (fork `cppMethodOf`, name-matcher.ts:18682-18693).
fn own_method(cls: &str, name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut own: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("{cls}::{name}"))
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Method) && matches!(n.language, Language::Cpp | Language::C))
        .collect();
    own.sort_by(|a, b| pick_order(a, b, &r.file_path));
    if r.reference_name.contains("().") {
        return own.into_iter().next();
    }
    cpp_overload_for(own, name, r, ctx)
}

fn inherited(
    cls: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
    depth: usize,
    seen: &mut HashSet<String>,
) -> Option<Node> {
    let own = own_method(cls, name, r, ctx);
    if own.is_some() || depth >= MAX_BASE_DEPTH {
        return own;
    }
    seen.insert(cls.to_owned());
    for base in bases.bases(cls, ctx).iter() {
        if seen.contains(base) {
            continue;
        }
        if let Some(found) = inherited(base, name, r, ctx, bases, depth + 1, seen) {
            return Some(found);
        }
    }
    None
}

/// The method `name` of the C++ class `cls` (a qualified name): its own `cls::name` method nodes, ordered with those
/// in the call's file `r.file_path` first, then definitions before declarations, then by file path and start line;
/// of several (overloads, or a declaration and its out-of-line definition), the first for a chained call and else
/// the one the call's arguments fit (`cpp_overload_for`). Else the nearest one of a class it derives from, depth
/// first in the order its base clauses write them, at most `MAX_BASE_DEPTH` bases deep and each class once (fork
/// `cppMethodOf`, name-matcher.ts:18674-18706).
/// The fork's specialization pools (`cppSpecializationPool`), its ordering by visibility (`cppVisibleFirst`) and its
/// namesake-class narrowing are not ported.
pub(crate) fn cpp_method_of(
    cls: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
) -> Option<Node> {
    inherited(cls, name, r, ctx, bases, 0, &mut HashSet::new())
}
