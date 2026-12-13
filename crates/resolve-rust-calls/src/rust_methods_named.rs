//! `rust_methods_named`: methods indexed under a Rust owner name.

use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub fn rust_methods_named(owner: &str, name: &str, cx: RustCx) -> Vec<Node> {
    let qualified = format!("{owner}::{name}");
    cx.ctx
        .shared_nodes_by_name(name)
        .iter()
        .filter(|n| {
            n.language == Language::Rust
                && n.kind == NodeKind::Method
                && (n.qualified_name == qualified
                    || n.qualified_name.ends_with(&format!("::{qualified}")))
        })
        .cloned()
        .collect()
}
