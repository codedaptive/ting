//! `SwiftTypes::type_nodes_at`: a type's declaration and every extension of it.

use crate::swift_types::SwiftTypes;
use shared_model::Language;
use shared_model::Node;

impl SwiftTypes<'_> {
    /// The nodes of the type `decl` declares at `path`: `decl` and every `extension` of it, in any file (fork
    /// `typeNodesAt`).
    pub fn type_nodes_at(&self, decl: &Node, path: &str) -> Vec<Node> {
        let mut nodes = vec![decl.clone()];
        for n in self.ctx.get_nodes_by_name(&decl.name) {
            if n.id == decl.id || n.language != Language::Swift || !self.is_extension(&n) {
                continue;
            }
            let extended = self
                .extended_path(&n)
                .unwrap_or_else(|| n.qualified_name.clone());
            if self.is_path(&extended, path) {
                nodes.push(n);
            }
        }
        nodes
    }
}
