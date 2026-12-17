//! `value_of`: what an expression evaluates to in a loader (4fdda779 frameworks/react.ts:1809-1868).

use std::sync::LazyLock;

use regex::Regex;

use resolve_react_bindings::js_regex;
use shared_text::trim_js_whitespace as js_trim;
use crate::loaded::Loaded;
use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;
use crate::loader_value::loader_value;
use resolve_framework_object_literal::match_bracket;
use crate::member_of::member_of;
use resolve_react_bindings::top_level_items;

static AWAIT: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| js_regex(r"^await\b\s*"));
static HEAD: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    js_regex(r"^(?:(import)\s*\(|(Promise)\s*\.\s*all\s*\(|([A-Za-z_$][\w$]*)|\()")
});
// The fork's `^\s*(["'])([^"'`]+)\1\s*$`, its back-reference written out as one branch per quote.
static SPEC: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r#"^\s*(?:"([^"'`]+)"|'([^"'`]+)')\s*$"#));
static THEN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^\s*\??\.\s*then\s*\("));
static DOT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^\s*\??\.\s*([A-Za-z_$][\w$]*)"));
static BRACKET: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r#"^\s*\[\s*(?:"([A-Za-z_$][\w$]*)"|'([A-Za-z_$][\w$]*)')\s*\]"#));

/// The value of `text` in `scope`: an object or array literal, `import('./x')`, `Promise.all([…])`, a name, or a
/// parenthesized expression, then each `.name`, `?.name`, `['name']` and `.then(…)` on it. `await` and parentheses
/// around the whole change nothing. `None` for an expression this does not read.
pub fn value_of(text: &str, scope: ScopeId, scopes: &mut Scopes) -> Option<Loaded> {
    let mut s = js_trim(text);
    loop {
        let before = s;
        if let Some(m) = AWAIT.as_ref().ok()?.find(s) {
            s = &s[m.end()..];
        }
        if s.starts_with('(') && match_bracket(s, 0) == Some(s.len() - 1) {
            s = js_trim(&s[1..s.len() - 1]);
        }
        if s == before {
            break;
        }
    }
    if s.starts_with('{') || s.starts_with('[') {
        if match_bracket(s, 0) != Some(s.len() - 1) {
            return None;
        }
        let inside = &s[1..s.len() - 1];
        if s.starts_with('{') {
            return Some(Loaded::Object {
                text: inside.to_string(),
                scope,
            });
        }
        let items = top_level_items(inside);
        let items = items.into_iter().map(|item| {
            if item.is_empty() {
                None
            } else {
                value_of(item, scope, scopes)
            }
        });
        return Some(Loaded::Array {
            items: items.collect(),
        });
    }
    let head = HEAD.as_ref().ok()?.captures(s)?;
    let (value, at) = match head.get(3) {
        Some(name) => (scopes.name_value(name.as_str(), scope), name.end()),
        None => {
            let open = head.get(0)?.end() - 1;
            let close = match_bracket(s, open)?;
            let inside = &s[open + 1..close];
            let value = if head.get(1).is_some() {
                let spec = SPEC.as_ref().ok()?.captures(inside);
                spec.and_then(|c| c.get(1).or(c.get(2)))
                    .map(|m| Loaded::Module {
                        spec: m.as_str().to_string(),
                    })
            } else if head.get(2).is_some() {
                value_of(inside, scope, scopes).filter(|all| matches!(all, Loaded::Array { .. }))
            } else {
                value_of(inside, scope, scopes)
            };
            (value, close + 1)
        }
    };
    follow_members(s, at, value, scope, scopes)
}

/// Each `.then(…)`, `.name`, `?.name` and `['name']` on `value` from `i` in `s`.
fn follow_members(
    s: &str,
    mut i: usize,
    mut value: Option<Loaded>,
    scope: ScopeId,
    scopes: &mut Scopes,
) -> Option<Loaded> {
    while let Some(current) = value.take() {
        if i >= s.len() {
            return Some(current);
        }
        let rest = &s[i..];
        if let Some(then) = THEN.as_ref().ok()?.find(rest) {
            let open = i + then.end() - 1;
            let close = match_bracket(s, open)?;
            if !matches!(current, Loaded::Module { .. }) {
                return None;
            }
            let callback = top_level_items(&s[open + 1..close])
                .first()
                .copied()
                .filter(|c| !c.is_empty());
            value =
                callback.and_then(|callback| loader_value(callback, scope, Some(current), scopes));
            i = close + 1;
            continue;
        }
        let (name, len) = if let Some(dot) = DOT.as_ref().ok()?.captures(rest) {
            (dot.get(1)?.as_str(), dot.get(0)?.end())
        } else {
            let bracket = BRACKET.as_ref().ok()?.captures(rest)?;
            (
                bracket.get(1).or(bracket.get(2))?.as_str(),
                bracket.get(0)?.end(),
            )
        };
        value = member_of(Some(current), name, scopes);
        i += len;
    }
    None
}
