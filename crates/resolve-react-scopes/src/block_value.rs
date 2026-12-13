//! `block_value`: what a function body hands back from its first top-level `return` (4fdda779
//! frameworks/react.ts:1706-1761, with `declare`).

use std::sync::LazyLock;

use regex::Regex;

use crate::bind_pattern::bind_pattern;
use resolve_react_bindings::initializer_at;
use resolve_react_bindings::identifier_len;
use resolve_react_bindings::js_regex;
use crate::loaded::Loaded;
use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;
use resolve_framework_object_literal::match_bracket;
use resolve_framework_object_literal::skip_string;
use resolve_react_bindings::statement_end;
use crate::value_of::value_of;
use resolve_framework_object_literal::skip_js_space;

/// How far past `function`/`class`, and into a declarator, a name is looked for (the fork reads 128 units).
const NAME_REACH: usize = 128;

static DECLARED_NAME: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^\s*\*?\s*([A-Za-z_$][\w$]*)"));

/// The value of the body's first top-level `return`, its `const`/`let`/`var` declarations bound on the way and its
/// `function`/`class` names bound to nothing. Nested blocks and functions are stepped over. `None` when it returns
/// nothing this reads, or a bracket or string does not close.
pub(crate) fn block_value(body: &str, scope: ScopeId, scopes: &mut Scopes) -> Option<Loaded> {
    let b = body.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if matches!(b[i], b'"' | b'\'' | b'`' | b'{' | b'(' | b'[') {
            let end = if matches!(b[i], b'{' | b'(' | b'[') {
                match_bracket(body, i)
            } else {
                skip_string(body, i)
            };
            i = end? + 1;
            continue;
        }
        let len = body.get(i..).map_or(0, identifier_len);
        if len == 0 {
            i += 1;
            continue;
        }
        let after = i + len;
        let statement =
            i == 0 || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'_' | b'$' | b'.'));
        let word = &body[i..after];
        i = after;
        if !statement {
            continue;
        }
        match word {
            "return" => {
                return value_of(
                    &body[after..statement_end(body, after, false)],
                    scope,
                    scopes,
                )
            }
            "const" | "let" | "var" => i = declare(body, after, scope, scopes),
            "function" | "class" => {
                let reach = floor_boundary(body, after + NAME_REACH);
                if let Some(name) = DECLARED_NAME
                    .as_ref()
                    .ok()
                    .and_then(|re| re.captures(&body[after..reach]))
                {
                    scopes.bind(scope, &name[1], None);
                }
            }
            _ => {}
        }
    }
    None
}

/// Bind each declarator of the declaration whose first pattern starts at `at`; where the declaration ends.
fn declare(body: &str, at: usize, scope: ScopeId, scopes: &mut Scopes) -> usize {
    let b = body.as_bytes();
    let mut i = at;
    loop {
        i = skip_js_space(body, i);
        let end = if matches!(b.get(i), Some(b'{' | b'[')) {
            match_bracket(body, i).map_or(0, |close| close + 1)
        } else {
            i + body.get(i..).map_or(0, identifier_len).min(NAME_REACH)
        };
        if end <= i {
            return end.max(i + 1);
        }
        let pattern = &body[i..end];
        let mut stop = end;
        match initializer_at(body, end) {
            None => bind_pattern(scopes, scope, pattern, None),
            Some(init) => {
                stop = statement_end(body, init, true);
                let value = value_of(&body[init..stop], scope, scopes);
                bind_pattern(scopes, scope, pattern, value);
            }
        }
        stop = skip_js_space(body, stop);
        if b.get(stop) != Some(&b',') {
            return stop;
        }
        i = stop + 1;
    }
}

/// `at`, or the char boundary before it, within `text`.
fn floor_boundary(text: &str, at: usize) -> usize {
    (0..=at.min(text.len()))
        .rev()
        .find(|&k| text.is_char_boundary(k))
        .unwrap_or(0)
}
