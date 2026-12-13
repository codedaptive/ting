//! `retarget_self_overload`: a call's name-match answer moved to the same-owner overload its argument count fits.

use std::sync::LazyLock;

use resolve_call_syntax::cpp_paren_list_after;
use resolve_call_syntax::split_top_level;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
use regex::Regex;

/// The languages that take the rule. The fork's `OVERLOADING_LANGUAGES` (name-matcher.ts:32378) also holds csharp,
/// java, swift, cpp, dart, vbnet and solidity; only Kotlin and Scala are enabled here. Not ported: C++'s self-call-only
/// gate (:32395), Swift's closure pick (:32405-32408) and Java's pick by argument types (:32412-32423); Swift's label
/// pick (:32427-32437) is `retarget_swift_overload`.
const OVERLOADING_LANGUAGES: &[Language] = &[Language::Kotlin, Language::Scala];

/// A parameter that takes any number of arguments: a C++ pack or C-style `...`, C#'s `params `, Kotlin's `vararg `
/// (fork name-matcher.ts:32608).
static PACK: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\.\.\.|\bparams\s|\bvararg\s").ok());

/// An innermost `<…>`, dropped before the pack test so a type argument's `...` does not count (fork :32608).
static ANGLES: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"<[^<>]*>").ok());

/// How many arguments a declaration takes: `max` is `usize::MAX` when a parameter is a pack.
#[derive(Clone, Copy)]
struct Arity {
    min: usize,
    max: usize,
}

impl Arity {
    fn fits(self, argc: usize) -> bool {
        argc >= self.min && argc <= self.max
    }
}

/// A target's name, its own arity and its same-owner overloads' ids and arities (`None`: no parameter list read).
struct OverloadSet {
    name: String,
    own: Option<Arity>,
    siblings: Vec<(String, Option<Arity>)>,
}

fn is_callable(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Method | NodeKind::Function)
}

/// The qualified name up to its last `::`, or empty when it has none.
fn owner_of(qualified_name: &str) -> &str {
    qualified_name.rfind("::").map_or("", |cut| &qualified_name[..cut])
}

fn is_pack(parameter: &str) -> bool {
    let bare = ANGLES.as_ref().map_or(parameter.into(), |angles| angles.replace_all(parameter, ""));
    PACK.as_ref().is_some_and(|pack| pack.is_match(&bare))
}

/// The arity read from the parameter list after `name` on the declaration's first line or the eleven after it: a
/// parameter with `=` is optional, a pack makes the maximum unbounded, an empty or `void` list takes none (fork
/// `overloadSetOf`'s `arity`, name-matcher.ts:32604-32611).
fn arity(n: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Arity> {
    let list = cpp_paren_list_after(ctx.read_lines(&n.file_path).as_deref(), n.start_line, 0, name)?;
    let parameters: Vec<String> = split_top_level(&list).into_iter().filter(|p| !p.is_empty() && p != "void").collect();
    let min = parameters.iter().filter(|p| !p.contains('=') && !is_pack(p)).count();
    let max = if parameters.iter().any(|p| is_pack(p)) { usize::MAX } else { parameters.len() };
    Some(Arity { min, max })
}

/// The method or function `id`'s overloads: the methods and functions of its name in its file whose qualified name has
/// its owner part; `None` when it is neither kind or has no such sibling (fork `overloadSetOf`,
/// name-matcher.ts:32595-32613).
fn overload_set_of(id: &str, ctx: &dyn ResolutionContext) -> Option<OverloadSet> {
    let own = ctx.get_node_by_id(id).filter(|n| is_callable(n.kind))?;
    let owner = owner_of(&own.qualified_name);
    let siblings: Vec<(String, Option<Arity>)> = ctx
        .shared_nodes_in_file(&own.file_path)
        .iter()
        .filter(|n| n.name == own.name && n.id != own.id && is_callable(n.kind) && owner_of(&n.qualified_name) == owner)
        .map(|n| (n.id.clone(), arity(n, &own.name, ctx)))
        .collect();
    if siblings.is_empty() {
        return None;
    }
    Some(OverloadSet { own: arity(&own, &own.name, ctx), name: own.name, siblings })
}

/// A Kotlin or Scala call's answer `found`, moved to another overload when the call's argument count does not fit the
/// target's parameters: the target is kept when its arity fits, else the one same-owner sibling whose arity fits is
/// taken, else the target is kept, as it is when no argument list follows the name at the reference's line and column
/// (fork `retargetSelfOverload`, name-matcher.ts:32391-32442 without its Swift and Java branches, applied to
/// `matchReference`'s answer at :32316).
pub(crate) fn retarget_self_overload(found: ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> ResolvedRef {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !OVERLOADING_LANGUAGES.contains(&r.language) {
        return found;
    }
    let Some(set) = overload_set_of(&found.target_node_id, ctx) else { return found };
    let Some(own) = set.own else { return found };
    let Some(arguments) = cpp_paren_list_after(ctx.read_lines(&r.file_path).as_deref(), r.line, r.column as usize, &set.name) else {
        return found;
    };
    // An empty or blank list splits into no pieces: no arguments.
    let argc = split_top_level(&arguments).len();
    if own.fits(argc) {
        return found;
    }
    let mut fitting = set.siblings.into_iter().filter(|(_, arity)| arity.is_some_and(|a| a.fits(argc)));
    match (fitting.next(), fitting.next()) {
        (Some((target_node_id, _)), None) => ResolvedRef { target_node_id, ..found },
        _ => found,
    }
}
