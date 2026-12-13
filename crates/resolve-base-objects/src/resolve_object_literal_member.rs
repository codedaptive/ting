//! `resolve_object_literal_member`: `container.member` found by containment in an object literal (fork
//! name-matcher.ts:15431).

use super::is_object_literal_language::is_object_literal_language;
use super::object_literal_property::object_literal_property;
use super::range_within::range_within;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Node, NodeKind, ReferenceKind};

/// Whether two nodes span the same source range (fork `sameRange`, name-matcher.ts:15408-15415).
fn same_range(a: &Node, b: &Node) -> bool {
    (a.start_line, a.start_column, a.end_line, a.end_column) == (b.start_line, b.start_column, b.end_line, b.end_column)
}

/// A function or method.
fn is_callable(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Function | NodeKind::Method)
}

/// `container.member` where `container` is a constant or variable holding an object literal (fork
/// `resolveObjectLiteralMember`, name-matcher.ts:15431-15479): a node named `member` whose range lies inside the
/// container's, in the container's file. A call takes a function or method; another reference also a property,
/// variable or constant. When the container's text names `member`'s own property, the node must start inside that
/// property's text; a property whose value is another binding's name (`{ getUser }`, `{ getUser: fetchUser }`), or
/// no such property at all, answers `None` (`::resolve`'s `resolve_object_literal_binding` follows a binding). A
/// candidate inside another callable's body is that callable's local and is dropped, unless that callable spans the
/// same range (a property over its arrow function). A callable wins over a value, then the earliest in source order.
/// `None` for a container that is no constant or variable, outside the object-literal languages, or of another
/// language family than the reference.
pub fn resolve_object_literal_member(
    container: &Node,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    confidence: f64,
    resolved_by: ResolvedBy,
) -> Option<ResolvedRef> {
    if !matches!(container.kind, NodeKind::Constant | NodeKind::Variable)
        || !is_object_literal_language(container.language)
        || !same_language_family(container.language, r.language)
    {
        return None;
    }
    let is_call = r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
    let accepts = |n: &Node| {
        is_callable(n) || (!is_call && matches!(n.kind, NodeKind::Property | NodeKind::Variable | NodeKind::Constant))
    };
    let in_file = ctx.get_nodes_in_file(&container.file_path);
    let inside: Vec<&Node> = in_file.iter().filter(|n| n.id != container.id && range_within(n, container)).collect();
    let contains = match object_literal_property(container, member, ctx) {
        None => None,
        Some(Some((None, contains))) => Some(contains),
        Some(_) => return None,
    };
    let mut candidates: Vec<&Node> = inside
        .iter()
        .copied()
        .filter(|n| n.name == member && accepts(n) && contains.as_ref().is_none_or(|within| within(n)))
        .filter(|c| {
            !inside.iter().any(|b| is_callable(b) && b.id != c.id && !same_range(b, c) && range_within(c, b))
        })
        .collect();
    candidates.sort_by_key(|n| (!is_callable(n), n.start_line, n.start_column));
    let target = candidates.first()?;
    Some(ResolvedRef::new(r, &target.id, confidence, resolved_by))
}
