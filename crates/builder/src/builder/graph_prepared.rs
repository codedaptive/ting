#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphPrepared {
    Published { identity: String },
    KeptWithoutPointer { identity: String },
    AlreadyPublished { identity: String },
}
