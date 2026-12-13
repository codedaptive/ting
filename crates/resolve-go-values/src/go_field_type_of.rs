//! `go_field_type_of`: the type of a field of a Go value.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_syntax::{go_normalize_type, is_go_type_literal};
use resolve_go_types::GoTypeText;
use resolve_go_memo::GoMemo;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped, go_struct_of};

/// A qualifier before an embedded type's name, `pkg.` (fork line 27526).
static QUALIFIER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*\.").ok());

/// How many levels of embedding a field is looked for through (fork line 27514).
const EMBED_LEVELS: usize = 4;

/// The type of field `name` of a value of type `t`: one its struct declares, or one a struct it embeds promotes, the
/// shallowest as Go's selector picks it; a pointer is dereferenced first (fork `goFieldTypeOf`,
/// `src/resolution/name-matcher.ts:27504-27544`). Two at the same level are ambiguous: `None`. `Some(None)` for a
/// field no project struct at a level declares, beside an embedded type from outside the project and nothing more to
/// look through: it is that outside type's.
pub(crate) fn go_field_type_of(
    t: &GoTypeText,
    name: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> GoTyped {
    let text = t.text.strip_prefix('*').unwrap_or(&t.text);
    if text.starts_with('*') || is_go_type_literal(text) || depth > GO_VALUE_DEPTH {
        return None;
    }
    let mut level = vec![GoTypeText { text: text.to_string(), ..t.clone() }];
    let mut seen = HashSet::new();
    for _ in 0..EMBED_LEVELS {
        if level.is_empty() {
            break;
        }
        let (mut found, mut next, mut outside) = (Vec::new(), Vec::new(), false);
        for ty in &level {
            let Some(found_struct) = go_struct_of(ty, ctx, go, depth + 1) else { continue };
            let Some((members, file)) = found_struct else {
                outside = true;
                continue;
            };
            let typed = |written: &str| GoTypeText {
                text: go_normalize_type(written),
                file: file.clone(),
                params: Some(Rc::clone(&members.params)),
            };
            found.extend(members.fields.get(name).map(|own| typed(own)));
            // An embedded field is named after its type: `client.KV` for `struct { KV; … }`.
            found.extend(members.embedded.iter().filter(|e| embedded_field_name(e) == name).map(|e| typed(e)));
            for e in &members.embedded {
                if seen.insert(format!("{file}\0{e}")) {
                    next.push(typed(e));
                }
            }
        }
        match found.len() {
            1 => return Some(found.pop()),
            0 => {}
            _ => return None,
        }
        if outside && next.is_empty() {
            return Some(None);
        }
        level = next;
    }
    None
}

/// The field name an embedded type gives: `KV` of `*client.KV` or `KV[T]`.
fn embedded_field_name(embedded: &str) -> String {
    let text = go_normalize_type(embedded);
    let text = text.strip_prefix('*').unwrap_or(&text);
    let text = match text.find('[') {
        Some(open) if text.ends_with(']') => &text[..open],
        _ => text,
    };
    QUALIFIER.as_ref().map_or(text.to_string(), |re| re.replace(text, "").into_owned())
}
