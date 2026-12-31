use super::SearchTotals;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerSearchTotals {
    pub own: SearchTotals,
    pub hidden: SearchTotals,
}
