#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishOutcome {
    Published,
    KeptWithoutPointer,
    Discarded,
}
