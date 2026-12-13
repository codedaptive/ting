//! `Decision`: exclusive answers are distinct from absent or unread receiver evidence.

use resolve_base_model::types::ResolvedRef;

#[derive(Debug, PartialEq)]
pub enum Decision {
    NotApplicable,
    /// Binding evidence cannot decide the target (ambiguous or unread); carries its source line.
    Unread(usize),
    /// An authoritative result, including no project target.
    Answer(Option<ResolvedRef>),
}
