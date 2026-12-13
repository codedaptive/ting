//! A fractional maxFiles has distinct fork semantics for pin loops and allocation slices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ExploreFileLimits {
    pub raw: f64,
    /// A loop with `length < maxFiles` admits the ceiling, including explicit query paths.
    pub pin_cap: usize,
    /// JavaScript `slice(0, maxFiles)` admits the floor; these allowances govern source admission.
    pub allocation_cap: usize,
}
