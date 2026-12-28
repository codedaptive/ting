#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLineageGraph {
    pub id: i64,
    pub commit: String,
    pub state: String,
}
