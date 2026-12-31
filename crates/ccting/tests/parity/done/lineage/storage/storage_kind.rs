#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageKind {
    Graph,
    Generation,
    Search,
    Other,
}
