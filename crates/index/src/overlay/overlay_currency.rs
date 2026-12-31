#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCurrency {
    Current,
    Marked,
    Stale,
}
