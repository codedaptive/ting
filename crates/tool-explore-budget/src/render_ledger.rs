//! Source promises and delivered sections, owned by exactly one explore call.
use crate::FileSection;
pub struct RenderLedger {
    pub sections: Vec<FileSection>,
    pub total_chars: usize,
    pub files_included: usize,
    pub source_spent: usize,
    pub new_source_chars: usize,
    pub reserved_so_far: usize,
    pub unsettled_soft: usize,
    pub reserved_total: usize,
    pub render_ceiling: usize,
}
