use ::store::{CountReads, EdgeReads, FileReads, NodeReads, ReferenceReads, SyncReads};

pub trait ContextReads: NodeReads + FileReads + EdgeReads + ReferenceReads + SyncReads + CountReads + Sync {}

impl<T: NodeReads + FileReads + EdgeReads + ReferenceReads + SyncReads + CountReads + Sync> ContextReads for T {}
