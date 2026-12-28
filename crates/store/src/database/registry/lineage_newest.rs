use super::LineageGraph;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageNewest {
    pub newest: Option<LineageGraph>,
    pub in_progress: Option<LineageGraph>,
    pub pinned: Option<LineageGraph>,
}
