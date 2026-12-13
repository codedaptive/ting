//! `has_any_possible_match`: the pre-filter that skips names no node could answer.

use resolve_base_model::context::ResolutionContext;

fn known(name: &str, ctx: &dyn ResolutionContext) -> bool {
    !name.is_empty() && !ctx.shared_nodes_by_name(name).is_empty()
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// Whether some node carries the reference name, or a part of it (fork `hasAnyPossibleMatch`, answered by
/// `shared_nodes_by_name`, which `StoreContext` answers empty, without a store read, for a name outside its known-names
/// set): the name; for `obj.member`, `Class::member`, `a:b` and `a$b` the receiver (also
/// capitalized), the member, and for a longer dotted or `::` path its last segment; for a path, its file name.
pub fn has_any_possible_match(name: &str, ctx: &dyn ResolutionContext) -> bool {
    if known(name, ctx) {
        return true;
    }
    let split = |sep: &str| {
        name.find(sep)
            .filter(|&i| i > 0)
            .map(|i| (&name[..i], &name[i + sep.len()..]))
    };
    if let Some((receiver, member)) = split(".") {
        let tail = name.rsplit('.').next().unwrap_or("");
        if known(receiver, ctx)
            || known(member, ctx)
            || known(&capitalized(receiver), ctx)
            || known(tail, ctx)
        {
            return true;
        }
    }
    if let Some((receiver, member)) = split("::") {
        let tail = name.rsplit("::").next().unwrap_or("");
        if known(receiver, ctx) || known(member, ctx) || known(tail, ctx) {
            return true;
        }
    }
    for sep in [":", "$"] {
        if sep == ":" && name.contains("::") {
            continue;
        }
        if let Some((receiver, member)) = split(sep) {
            if known(member, ctx) || known(receiver, ctx) || known(&capitalized(receiver), ctx) {
                return true;
            }
        }
    }
    name.rfind('/')
        .filter(|&i| i > 0)
        .is_some_and(|i| known(&name[i + 1..], ctx))
}
