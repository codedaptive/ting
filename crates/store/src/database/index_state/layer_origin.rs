#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerOrigin {
    Own { generation: u64 },
    Graph { branch: Option<String>, identity: String },
}
