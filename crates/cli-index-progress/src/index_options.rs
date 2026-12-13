//! Parsed index-maintenance command switches.

/// Command-specific validation happens in `parse_index_args`; `init --index` is deliberately a no-op.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexOptions {
    pub path: Option<String>,
    pub force: bool,
    pub quiet: bool,
    pub verbose: bool,
    pub yes: bool,
}
