//! `match_rust_as_mut_chain_call`: declared lending pointers and pin-project fields decide these calls.

use crate::match_rust_self_call::match_rust_self_call;
use crate::rust_field_declaration::rust_field_declaration;
use crate::rust_lent_call::rust_lent_call;
use resolve_rust_call_shape::rust_self_wrapper;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_bindings::rust_binding_at;
use resolve_rust_types::rust_name_captures;
use resolve_rust_type_lookup::RustCallResult;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use ::resolve_base::types::UnresolvedRef;
use regex::Regex;
use std::sync::LazyLock;

/// The chain up to the called name: a local or `self`, an optional field, then `.as_mut()` or `.as_ref()`, an optional
/// `?`, and the dot before the name.
const CHAIN_HEAD: &str =
    r"^(self|[a-z_]\w*)(?:\s*\.\s*([a-z_]\w*))?\s*\.\s*as_(?:mut|ref)\s*\(\s*\)\s*(\?)?\s*\.\s*";

/// `CHAIN_HEAD` alone, compiled once. The name-built pattern is `CHAIN_HEAD` followed by more, so a text this does not
/// match cannot match it either, and no pattern is built for that text.
static CHAIN_HEAD_ONLY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(CHAIN_HEAD).ok());

pub(crate) fn match_rust_as_mut_chain_call(r: &UnresolvedRef, cx: RustCx) -> RustCallResult {
    let Some(scopes) = rust_scopes_of(&r.file_path, cx) else {
        return RustCallResult::NotApplicable;
    };
    let at = rust_ref_offset(r, cx);
    let Some(text) = scopes.code.get(at..) else {
        return RustCallResult::NotApplicable;
    };
    if !CHAIN_HEAD_ONLY.as_ref().is_some_and(|head| head.is_match(text)) {
        return RustCallResult::NotApplicable;
    }
    let Some(m) = rust_name_captures(&r.reference_name, text, |name| {
        format!(r"{CHAIN_HEAD}{name}\s*(?:\(|::<)")
    }) else {
        return RustCallResult::NotApplicable;
    };
    let tried = !m[3].is_empty();
    let Some(caller) = cx.ctx.get_node_by_id(&r.from_node_id) else {
        return RustCallResult::NotApplicable;
    };
    if m[2].is_empty() && m[1] == "self" {
        return pinned_self_call(tried, &caller, r, cx);
    }
    let text = if m[2].is_empty() {
        rust_binding_at(&scopes, &m[1], at)
            .filter(|(_, ambiguous)| !ambiguous)
            .and_then(|(b, _)| b.ty.clone())
    } else {
        field_text(&scopes, at, &m, &caller, r, cx)
    };
    let Some(text) = text else {
        return RustCallResult::NotApplicable;
    };
    rust_lent_call(
        RustWrittenType {
            text,
            file: r.file_path.clone(),
            at,
            ..Default::default()
        },
        tried,
        r,
        cx,
    )
}

/// `self.as_mut().m()` or `self.as_ref().m()` in a method whose `self` is a `Pin`: the caller's own method. With `?`, or any other self, the
/// shape decides nothing.
fn pinned_self_call(
    tried: bool,
    caller: &::shared::Node,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustCallResult {
    if !tried && rust_self_wrapper(caller).as_deref() == Some("Pin") {
        RustCallResult::Answer(match_rust_self_call(&r.reference_name, r, cx))
    } else {
        RustCallResult::NotApplicable
    }
}

fn field_text(
    scopes: &resolve_rust_blocks::RustScopes,
    at: usize,
    m: &[String],
    caller: &::shared::Node,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<String> {
    let projected = m[1] != "self";
    if projected
        && !rust_binding_at(scopes, &m[1], at)
            .and_then(|(b, _)| b.init.as_ref())
            .is_some_and(|v| {
                v.starts_with("self.project()") || v.starts_with("self.as_mut().project()")
            })
    {
        return None;
    }
    let owner = caller
        .qualified_name
        .rsplit_once("::")
        .and_then(|p| p.0.rsplit("::").next())?;
    rust_field_declaration(owner, &m[2], r, cx).map(|(text, pinned)| {
        if projected && pinned {
            format!("Pin<&mut {text}>")
        } else {
            text
        }
    })
}
