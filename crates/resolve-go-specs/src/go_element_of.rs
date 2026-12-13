//! `go_element_of`: what indexing a Go value gives.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

use resolve_go_syntax::{go_closing_bracket, go_normalize_type, is_go_type_literal};
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_memo::GoMemo;
use crate::go_type_spec_of::go_type_spec_of;
use crate::is_go_array_text::is_go_array_text;
use crate::go_typed::GoTyped;
use crate::go_value_depth::GO_VALUE_DEPTH;

/// What `x[i]` is for an `x` of type `t`: a slice's, an array's or an array pointer's element, a map's value, the
/// same of a named type's underlying type (fork `goElementOf`, `src/resolution/name-matcher.ts:27569-27599`). A
/// string's bytes have no method: `Some(None)`. Any other pointer is indexed only once dereferenced, `(*p)[i]`:
/// `None`. `t` itself when it is no type or the reader is too deep.
pub fn go_element_of(t: GoTyped, ctx: &dyn ResolutionContext, go: &GoMemo, depth: u32) -> GoTyped {
    let Some(Some(t)) = t else { return t };
    if depth > GO_VALUE_DEPTH {
        return Some(Some(t));
    }
    let mut s = t.text.as_str();
    if let Some(pointed) = s.strip_prefix('*') {
        s = pointed;
        if !is_go_array_text(s) {
            return None;
        }
    }
    if s.starts_with('[') || s.starts_with("map[") {
        let open = s.find('[')?;
        let element = go_closing_bracket(s, open).map_or("", |close| s[close + 1..].trim());
        return (!element.is_empty()).then(|| Some(GoTypeText { text: element.to_string(), ..t.clone() }));
    }
    if s == "string" {
        return Some(None);
    }
    if is_go_type_literal(s) {
        return None;
    }
    let Some((_, nodes)) = go_named_type_decls(&GoTypeText { text: s.to_string(), ..t.clone() }, ctx, go)? else {
        return Some(None);
    };
    for n in nodes.iter().filter(|n| n.kind == NodeKind::TypeAlias) {
        let Some(spec) = go_type_spec_of(n, ctx, go) else { continue };
        let underlying = GoTypeText {
            text: go_normalize_type(&spec.underlying),
            file: n.file_path.clone(),
            params: Some(Rc::clone(&spec.params)),
        };
        let element = go_element_of(Some(Some(underlying)), ctx, go, depth + 1);
        if element.is_some() {
            return element;
        }
    }
    None
}
