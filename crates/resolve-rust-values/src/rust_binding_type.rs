//! `rust_binding_type`: annotations, initializers and pattern fields all retain lexical type identity.

use crate::rust_iterated_element::rust_iterated_element;
use crate::rust_site_type::rust_site_type;
use crate::rust_tuple_field::rust_tuple_field;
use crate::rust_value_type::rust_value_type;
use resolve_scope_data::RustBinding;
use resolve_scope_data::RustBindingKind;
use resolve_scope_data::RustScopes;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub fn rust_binding_type(
    b: &RustBinding,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if let Some(text) = &b.ty {
        return Some(RustWrittenType {
            text: text.clone(),
            file: r.file_path.clone(),
            at: b.at,
            ..Default::default()
        });
    }
    if b.kind == RustBindingKind::For {
        let element = rust_iterated_element(b.scrutinee.as_deref()?, b.at, scopes, r, cx, depth)?;
        return match &b.site {
            Some(site) if site.path.is_empty() => rust_tuple_field(&element, site.index?),
            Some(_) => None,
            None => Some(element),
        };
    }
    if let Some(init) = &b.init {
        return rust_value_type(init, b.at, scopes, r, cx, depth);
    }
    rust_site_type(
        b.site.as_ref()?,
        b.scrutinee.as_deref(),
        b.at,
        scopes,
        r,
        cx,
        depth,
    )
}
