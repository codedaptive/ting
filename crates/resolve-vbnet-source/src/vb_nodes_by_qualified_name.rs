//! `vb_nodes_by_qualified_name`: a file's VB.NET nodes by qualified name.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

/// `file`'s VB.NET nodes keyed by lowercased qualified name, each list in file order (fork `nodesByQualifiedName`,
/// vbnet-receivers.ts:442-461).
pub(crate) fn vb_nodes_by_qualified_name(file: &str, ctx: &dyn ResolutionContext) -> HashMap<String, Vec<Node>> {
    let mut index: HashMap<String, Vec<Node>> = HashMap::new();
    for n in ctx.get_nodes_in_file(file) {
        if n.language == Language::Vbnet {
            index.entry(n.qualified_name.to_lowercase()).or_default().push(n);
        }
    }
    index
}
