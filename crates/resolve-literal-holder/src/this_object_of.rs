//! `this_object_of`: the object literal `this` is inside a caller (fork name-matcher.ts:15790).

use regex::Regex;
use std::sync::LazyLock;

use crate::is_object_literal_owner::is_object_literal_owner;
use crate::object_literal_owner_of::object_literal_owner_of;
use resolve_javascript::is_js_family;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::object_literal::line_at;
use ::resolve_base::object_literal::range_within;
use ::resolve_base::source_text::rust_byte_column;
use ::shared::Node;

/// An arrow function's text, `(a) =>`, `async (a) =>`, `a =>`, `<T>(a: T) =>`, and not `name(…) {` or `function …`
/// (fork `ARROW_HEAD`, name-matcher.ts:15751). `\w` spelled out: JavaScript's is ASCII-only.
static ARROW_HEAD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s*)?(?:[(<]|[A-Za-z_$][0-9A-Za-z_$]*\s*=>)"));

/// The node `n`'s qualified name's parent names, in `n`'s file and holding it (fork `qualifiedParentOf`,
/// name-matcher.ts:15743-15748).
fn qualified_parent_of(n: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let parent = n.qualified_name.rfind("::").filter(|&cut| cut > 0).map(|cut| &n.qualified_name[..cut])?;
    ctx.get_nodes_by_qualified_name(parent)
        .into_iter()
        .find(|p| p.file_path == n.file_path && p.id != n.id && range_within(n, p))
}

/// Whether an object literal's member is an arrow function, one with no `this` of its own: its first line from its
/// start column reads as an arrow's head (fork `isArrowMember`, name-matcher.ts:15754-15757).
fn is_arrow_member(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(lines) = ctx.read_lines(&n.file_path) else {
        return false;
    };
    let line = line_at(&lines, n.start_line);
    let text = &line[rust_byte_column(line, n.start_column)..];
    ARROW_HEAD.as_ref().is_ok_and(|head| head.is_match(text))
}

/// The caller whose scope `this` belongs to, for code written in `caller` (fork `thisScopeCaller`,
/// name-matcher.ts:15770-15787). An object literal's own method has the object and is returned as is. An arrow
/// member, and a value written in the literal, take the `this` of the code around the literal: the walk climbs from
/// the literal's holder to its qualified parent, at most 8 times. Any other caller, and any caller outside the JS
/// family, is its own scope. The fork memoises the answer per context; this walks on every call.
fn this_scope_caller(caller: &Node, ctx: &dyn ResolutionContext) -> Node {
    let mut cur = caller.clone();
    if !is_js_family(caller.language) {
        return cur;
    }
    for _ in 0..8 {
        let owner = if is_object_literal_owner(&cur) {
            Some(cur.clone())
        } else {
            object_literal_owner_of(&cur, ctx).filter(|_| is_arrow_member(&cur, ctx))
        };
        let Some(up) = owner.and_then(|owner| qualified_parent_of(&owner, ctx)) else {
            break;
        };
        cur = up;
    }
    cur
}

/// The object literal `this` is inside `caller`, as its holder (fork `thisObjectOf`, name-matcher.ts:15790-15794):
/// the owner of the object's own method that `this_scope_caller` settles on, when that method is no arrow function.
pub(crate) fn this_object_of(caller: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let scope = this_scope_caller(caller, ctx);
    object_literal_owner_of(&scope, ctx).filter(|_| !is_arrow_member(&scope, ctx))
}
