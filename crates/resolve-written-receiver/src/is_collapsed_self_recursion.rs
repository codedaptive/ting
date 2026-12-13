//! `is_collapsed_self_recursion`: whether a `this.<field>.m()` call is recursion through a field of the caller's own
//! class (fork `name-matcher.ts:4429-4445`).

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The class that owns the reference's caller and spans its line, by the last `::` segment before the caller's own
/// name (`:4432-4437`), with that class's source lines joined by `\n` (`:4439-4440`).
fn owner_class_body(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<(String, String)> {
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    let cut = caller.qualified_name.rfind("::").filter(|&cut| cut > 0)?;
    let owner = caller.qualified_name[..cut].rsplit("::").next()?.to_owned();
    let cls = ctx.get_nodes_in_file(&r.file_path).into_iter().find(|n| {
        n.kind == NodeKind::Class && n.name == owner && n.start_line <= r.line && n.end_line >= r.line
    })?;
    let source = ctx.read_file(&r.file_path).unwrap_or_default();
    let first = usize::try_from(cls.start_line).ok()?.saturating_sub(1);
    let last = usize::try_from(cls.end_line).ok()?;
    let body: Vec<&str> = source
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .take(last)
        .skip(first)
        .collect();
    Some((owner, body.join("\n")))
}

/// The type the class body declares `field` with: an annotation `field: T` (also `#field`, `field?:`, `field!:`),
/// else a construction `this.field = new T` (`:4441-4443`). JS `\w` and `\b` are ASCII, written as ASCII classes.
fn declared_type(body: &str, field: &str) -> Option<String> {
    let f = regex::escape(field);
    let annotated = cached_regex(&format!(r"(?m)(?:^|[\s(,])#?{f}\s*[?!]?\s*:\s*([A-Za-z_$][0-9A-Za-z_$]*)"))?;
    let constructed = cached_regex(&format!(r"(?:^|[^0-9A-Za-z_])this\.{f}\s*=\s*new\s+([A-Za-z_$][0-9A-Za-z_$]*)"))?;
    annotated
        .captures(body)
        .or_else(|| constructed.captures(body))
        .map(|c| c[1].to_owned())
}

/// Whether `links`, the members between `this` and the method (see `WrittenReceiver`), are one field, not a call,
/// that the caller's class declares with the class's own type: `this.next.register()` inside `Service::register`
/// with `next: Service`. The fork's `chain.root` is always `'this'` from its one caller (:4426), so it is no
/// parameter here. False when the caller, its owner segment or a class of that name spanning the reference's line
/// is missing.
pub fn is_collapsed_self_recursion(links: &[String], r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let [link] = links else {
        return false;
    };
    if link.contains('(') {
        return false;
    }
    let field = link.strip_prefix('#').unwrap_or(link);
    owner_class_body(r, ctx).is_some_and(|(owner, body)| declared_type(&body, field).is_some_and(|t| t == owner))
}
