#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreState {
    Preparing,
    Publishing,
    Published,
    Retiring,
}
