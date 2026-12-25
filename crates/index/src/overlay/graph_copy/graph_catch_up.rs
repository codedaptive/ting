#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphCatchUp {
    Caught,
    BuildAgain,
    Stopped,
}
