use super::{GraphKey, GraphTarget};

impl GraphTarget {
    pub fn key(&self) -> GraphKey {
        GraphKey {
            repository: self.repository.clone(),
            commit: self.commit.clone(),
            parent: self.parent.clone(),
            scope_digest: self.scope_digest.clone(),
        }
    }
}
