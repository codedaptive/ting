use super::NodeCatalog;

impl NodeCatalog {
    pub fn loaded_revision(&self) -> Option<u64> {
        self.revision
    }
}
