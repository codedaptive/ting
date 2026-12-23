use ::shared::{Language, Node, NodeKind};
use ::store::{CountReads, EdgeReads, FileReads, NodeReads, ReferenceReads, StoreError, SyncReads};

pub trait ContextReads: NodeReads + FileReads + EdgeReads + ReferenceReads + SyncReads + CountReads + Sync {
    fn nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Result<Vec<Node>, StoreError>;
}
