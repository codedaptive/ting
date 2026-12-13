//! One source snapshot split once for byte-exact slicing and constant-time window pricing.
pub struct SourceView<'a> {
    pub(super) lines: Vec<&'a str>,
    pub(super) numbered: bool,
    pub(super) cost_prefix: Vec<usize>,
}
