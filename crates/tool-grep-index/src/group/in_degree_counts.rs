/// Counts from grep-core.ts `IN_DEGREE_SQL`, including its questionable-call subtotal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InDegreeCounts {
    pub all: usize,
    pub questionable: usize,
}
