#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreFileVerdict {
    Missing,
    Ting,
    Foreign,
    Unknown,
}
