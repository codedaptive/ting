//! `rust_specialized`: concrete impl arguments precede blanket instantiations.

use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_bindings::rust_bounds_of;
use resolve_rust_blocks::rust_impl_at;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_context::RustCx;
use shared_model::Node;

fn args(method: &Node, cx: RustCx) -> Option<(String, String)> {
    let scopes = rust_scopes_of(&method.file_path, cx)?;
    let b = rust_impl_at(&scopes, rust_node_offset(method, &scopes.line_starts, cx))?;
    if b.is_trait {
        return None;
    }
    Some((
        resolve_rust_types::rust_impl_self_type(&scopes.code[b.at..b.from])?.2,
        b.generics.clone(),
    ))
}

pub fn rust_specialized(methods: Vec<Node>, want: &str, cx: RustCx) -> Vec<Node> {
    if methods.len() < 2 || want.is_empty() {
        return methods;
    }
    let norm = |text: &str| {
        split_rust_top_level(text, b',')
            .into_iter()
            .map(|p| p.split_whitespace().collect::<String>())
            .collect::<Vec<_>>()
    };
    let want = norm(want);
    let mut exact = Vec::new();
    let mut generic = Vec::new();
    for m in &methods {
        let Some((have, generics)) = args(m, cx) else {
            generic.push(m.clone());
            continue;
        };
        let have = norm(&have);
        if have == want {
            exact.push(m.clone());
        } else if have.len() == want.len()
            && have
                .iter()
                .zip(&want)
                .all(|(a, b)| a == b || rust_bounds_of(a, &[(&generics, "")]).is_some())
        {
            generic.push(m.clone());
        }
    }
    if !exact.is_empty() {
        exact
    } else if !generic.is_empty() {
        generic
    } else {
        methods
    }
}
