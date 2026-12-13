//! `rust_self_param_bounds`: positional struct parameters acquire only an impl parameter's own bounds.

use resolve_rust_bindings::rust_bounds_of;
use resolve_rust_blocks::rust_impl_at;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_blocks::RustScopes;
use resolve_rust_types::rust_impl_self_type;
use resolve_rust_types::RustWrittenType;
use std::collections::HashMap;

/// `struct Worker<S>` in `impl<T: Store> Worker<T>` maps S to T's bounds, not arbitrary argument substitutions.
pub(crate) fn rust_self_param_bounds(
    generics: &str,
    scopes: &RustScopes,
    at: usize,
    file: &str,
) -> HashMap<String, RustWrittenType> {
    let mut bounds = HashMap::new();
    let Some(block) = rust_impl_at(scopes, at).filter(|b| !b.is_trait) else {
        return bounds;
    };
    let Some((_, _, args, _)) = rust_impl_self_type(&scopes.code[block.at..block.from]) else {
        return bounds;
    };
    let params = split_rust_top_level(generics, b',');
    let args = split_rust_top_level(&args, b',');
    if params.len() != args.len() {
        return bounds;
    }
    for (param, arg) in params.iter().zip(args) {
        let param = param.split([':', '=']).next().unwrap_or_default().trim();
        if param.is_empty() || param.starts_with('\'') {
            continue;
        }
        if let Some(traits) = rust_bounds_of(arg, &[(&block.generics, &block.where_clause)])
            .filter(|ts| !ts.is_empty())
        {
            bounds.insert(
                param.to_string(),
                RustWrittenType {
                    text: traits.join(" + "),
                    file: file.to_string(),
                    at,
                    ..Default::default()
                },
            );
        }
    }
    bounds
}
