//! `SwiftTypes::inherited_type_names`: every type a Swift type inherits from or conforms to.

use std::collections::BTreeSet;
use std::sync::Arc;

use resolve_swift_paths::is_type_kind;
use crate::swift_types::SwiftTypes;
use shared_model::Language;

/// How many levels of inheritance the walk follows.
const DEPTH: usize = 4;

impl SwiftTypes<'_> {
    /// Every type a Swift type inherits from or conforms to, as declared in the project: transitively, a few levels.
    pub fn inherited_type_names(&self, type_name: &str) -> Arc<BTreeSet<String>> {
        if let Some(hit) = self.memo.inherited.get(type_name) {
            return hit;
        }
        let mut found = BTreeSet::new();
        let mut frontier = vec![type_name.to_string()];
        for _ in 0..DEPTH {
            if frontier.is_empty() {
                break;
            }
            let mut next = Vec::new();
            for name in &frontier {
                for node in self.ctx.get_nodes_by_name(name) {
                    if node.language != Language::Swift || !is_type_kind(node.kind) {
                        continue;
                    }
                    for sup in self.declared_supertypes(&node) {
                        if sup == type_name || found.contains(&sup) {
                            continue;
                        }
                        found.insert(sup.clone());
                        next.push(sup);
                    }
                }
            }
            frontier = next;
        }
        self.memo
            .inherited
            .put(type_name.to_string(), Arc::new(found))
    }
}
