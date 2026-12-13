//! `rust_trait_impl_call`: trait scope and concrete trait arguments select an impl's method.

use crate::is_rust_trait_callable::is_rust_trait_callable;
use crate::rust_first_arg_is::rust_first_arg_is;
use crate::rust_pick_method::rust_pick_method;
use crate::rust_specialized::rust_specialized;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

pub fn rust_trait_impl_call(
    own: Vec<Node>,
    args: &str,
    files: &[String],
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    let mut groups: Vec<(String, Vec<Node>)> = Vec::new();
    for m in own {
        let name = rust_trait_impl_header(&m, cx).map_or(String::new(), |h| h.trait_name);
        if let Some(g) = groups.iter_mut().find(|g| g.0 == name) {
            g.1.push(m);
        } else {
            groups.push((name, vec![m]));
        }
    }
    // Impls of several traits: keep the traits callable here (outside, or a project trait in scope). Two left is
    // ambiguous, as Rust asks which (fork name-matcher.ts:13572-13574).
    if groups.len() > 1 {
        groups.retain(|(t, ms)| is_rust_trait_callable(t, r, &ms[0], cx));
    }
    if groups.len() != 1 {
        return None;
    }
    let mut methods = rust_specialized(groups.remove(0).1, args, cx);
    let trait_args = |m: &Node| rust_trait_impl_header(m, cx).map_or(vec![], |h| h.trait_args);
    let first = trait_args(methods.first()?);
    if methods.iter().any(|m| trait_args(m) != first) {
        methods.retain(|m| {
            trait_args(m)
                .first()
                .is_some_and(|a| rust_first_arg_is(a, r, cx))
        });
        let first = trait_args(methods.first()?);
        if methods.iter().any(|m| trait_args(m) != first) {
            return None;
        }
    }
    rust_pick_method(&methods, files, r, 0.9, cx)
}
