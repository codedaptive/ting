//! `rust_through_wrapper`: wrapped-self methods, wrapper impls, then dereferenced methods.

use crate::rust_methods_named::rust_methods_named;
use resolve_rust_call_shape::rust_self_wrapper;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_type_lookup::rust_std_methods;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// Candidates after wrapper lookup; empty includes std's own methods, which have no project target.
pub fn rust_through_wrapper(
    wrapper: &str,
    name: &str,
    own: Vec<Node>,
    inner: Option<&str>,
    cx: RustCx,
) -> Vec<Node> {
    let through: Vec<Node> = own
        .iter()
        .filter(|n| rust_self_wrapper(n).as_deref() == Some(wrapper))
        .cloned()
        .collect();
    if !through.is_empty() {
        return through;
    }
    if rust_std_methods(wrapper, name, true) {
        return vec![];
    }
    let on_wrapper: Vec<Node> = rust_methods_named(wrapper, name, cx)
        .into_iter()
        .filter(|m| {
            rust_self_wrapper(m).is_none()
                && rust_trait_impl_header(m, cx).is_some_and(|h| {
                    h.self_args
                        .iter()
                        .any(|a| h.params.contains(a) || Some(a.as_str()) == inner)
                })
        })
        .collect();
    if !on_wrapper.is_empty() {
        on_wrapper
    } else {
        own
    }
}
