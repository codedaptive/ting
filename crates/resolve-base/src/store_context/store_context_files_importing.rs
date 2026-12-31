use super::{ContextReads, StoreContext};
use crate::context::ResolutionContext;
use ::shared::EdgeKind;
use ::store::EdgeReads;
use std::collections::BTreeSet;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_files_importing(&self, file: &str) -> Vec<String> {
        let nodes = self.get_nodes_in_file(file);
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        let edges = self.read("files_importing", || {
            self.keep(EdgeReads::edges_into(self.store, &ids, &[EdgeKind::Imports]))
        });
        let mut paths = BTreeSet::new();
        for edge in edges {
            if let Some(source) = self.get_node_by_id(&edge.source) {
                paths.insert(source.file_path);
            }
        }
        paths.remove(file);
        paths.into_iter().collect()
    }
}
