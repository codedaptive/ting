//! `go_sliced_type`: what slicing a Go value gives.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

use resolve_go_syntax::go_normalize_type;
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_memo::GoMemo;
use resolve_go_specs::{GoTyped, go_element_of, go_type_spec_of, is_go_array_text};

/// What `x[lo:hi]` is for an `x` of type `t`: a slice of the element of an array, an array pointer or a named array
/// type, else (a slice, a named slice type, a string) `t` (fork `goSlicedType`, `src/resolution/name-matcher.ts:
/// 27601-27622`). `None` for a pointer to anything but an array, or a named type that can't be told.
pub(crate) fn go_sliced_type(t: &GoTypeText, ctx: &dyn ResolutionContext, go: &GoMemo, depth: u32) -> GoTyped {
    let s = t.text.strip_prefix('*').unwrap_or(&t.text);
    let mut underlying = is_go_array_text(s).then(|| GoTypeText { text: s.to_string(), ..t.clone() });
    if underlying.is_none() && t.text.starts_with('*') {
        return None;
    }
    if underlying.is_none() && s != "string" && !s.starts_with('[') {
        let named = go_named_type_decls(t, ctx, go)?;
        for n in named.iter().flat_map(|(_, nodes)| nodes).filter(|n| n.kind == NodeKind::TypeAlias) {
            let Some(spec) = go_type_spec_of(n, ctx, go) else { continue };
            if is_go_array_text(&spec.underlying) {
                underlying = Some(GoTypeText {
                    text: go_normalize_type(&spec.underlying),
                    file: n.file_path.clone(),
                    params: Some(Rc::clone(&spec.params)),
                });
            }
        }
    }
    let Some(underlying) = underlying else { return Some(Some(t.clone())) };
    match go_element_of(Some(Some(underlying)), ctx, go, depth + 1) {
        Some(Some(element)) => Some(Some(GoTypeText { text: format!("[]{}", element.text), ..element })),
        other => other,
    }
}
