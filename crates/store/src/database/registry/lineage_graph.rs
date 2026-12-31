use super::StoreState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageGraph {
    pub graph_id: i64,
    pub commit: String,
    pub state: StoreState,
}
