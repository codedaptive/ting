//! `go_method_on_element`: the method a Go reference names on the type of its receiver.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

use resolve_go_syntax::{go_normalize_type, is_go_type_literal};
use resolve_go_types::{GoTypeText, go_alias_target, go_method_on_type, go_named_type_decls};
use resolve_go_memo::GoMemo;

/// A constraint that names one type, perhaps qualified, perhaps with type arguments (fork line 26978).
static NAMED_CONSTRAINT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?s)^[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)?(?:\[.*\])?$").ok()
});

/// The method `r` names on a receiver of type `t`; a pointer's is the type pointed to's (fork `goMethodOnElement`,
/// `src/resolution/name-matcher.ts:26963-26988`). A type parameter has the methods its constraint declares: a named
/// interface's (`[T Validator]`), or none of the project's (`[T any]`, `comparable`, `[T interface{ … }]`, a union).
/// `Some(None)` (the fork's null) when the type has no such method of the project's: a pointer to a pointer, a type
/// literal, a type from outside the project, an alias of one, or a project type the method lookup finds no method
/// on. `None` when the type can't be told: a type parameter with no constraint, a name no package declares.
pub fn go_method_on_element(
    t: &GoTypeText,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let mut text = t.text.strip_prefix('*').unwrap_or(&t.text).to_string();
    if text.starts_with('*') || is_go_type_literal(&text) {
        return Some(None);
    }
    if let Some(constraint) = t.params.as_ref().and_then(|p| p.get(&text)) {
        if constraint.is_empty() {
            return None;
        }
        text = go_normalize_type(constraint);
        if !NAMED_CONSTRAINT.as_ref().is_some_and(|re| re.is_match(&text)) || text == "comparable" {
            return Some(None);
        }
    }
    let Some((named, nodes)) = go_named_type_decls(&GoTypeText { text, ..t.clone() }, ctx, go)? else {
        return Some(None);
    };
    // An alias of a type from outside the project (`type Ctx = context.Context`) has that type's methods, none the
    // project declares.
    if nodes.iter().all(|n| go_alias_target(n, ctx, go) == Some(None)) {
        return Some(None);
    }
    let method = &r.reference_name;
    Some(go_method_on_type(&named.name, method, r, ctx, go, Some(&named.dir), 0.9, ResolvedBy::InstanceMethod, 0))
}
