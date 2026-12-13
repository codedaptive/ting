//! `loader_value`: what a function resolves to when called (4fdda779 frameworks/react.ts:1632-1643, with
//! `parameterPattern` :1696-1704).

use crate::bind_pattern::bind_pattern;
use crate::block_value::block_value;
use resolve_react_bindings::function_parts;
use resolve_react_bindings::identifier_len;
use crate::loaded::Loaded;
use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;
use resolve_framework_object_literal::match_bracket;
use resolve_react_bindings::top_level_items;
use crate::value_of::value_of;
use resolve_framework_object_literal::skip_js_space;

/// The value of the function `text` called with `param` for its first parameter, in a scope over `outer`: its
/// expression body's value, or what the first `return` of its block hands back. `None` for a function this does not
/// read, and for anything that is no function.
pub fn loader_value(
    text: &str,
    outer: ScopeId,
    param: Option<Loaded>,
    scopes: &mut Scopes,
) -> Option<Loaded> {
    let parts = function_parts(text)?;
    let scope = scopes.open(Some(outer));
    let mut first = Some(param);
    for p in top_level_items(parts.params) {
        bind_pattern(scopes, scope, parameter_pattern(p), first.take().flatten());
    }
    if parts.block {
        block_value(parts.body, scope, scopes)
    } else {
        value_of(parts.body, scope, scopes)
    }
}

/// A parameter's binding pattern without its type or default: `{ default: Page }` of `{ default: Page }: Module`.
fn parameter_pattern(param: &str) -> &str {
    let param = param
        .strip_prefix("...")
        .map_or(param, |rest| &rest[skip_js_space(rest, 0)..]);
    if param.starts_with('{') || param.starts_with('[') {
        return match_bracket(param, 0).map_or("", |close| &param[..=close]);
    }
    &param[..identifier_len(param)]
}
