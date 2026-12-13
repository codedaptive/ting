//! What this file is reserved, may spend, and can be funded without displacing pending files.
pub struct FileBudget {
    pub reserved: usize,
    pub allowance: usize,
    pub rule_allowance: usize,
    pub funded: usize,
    pub remaining_render: usize,
    pub source_limit: usize,
}
