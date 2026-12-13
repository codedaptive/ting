//! `RustCallResult`: exclusive answers are distinct from absent or unread receiver evidence.

use ::resolve_base::types::ResolvedRef;

#[derive(Debug)]
pub enum RustCallResult {
    NotApplicable,
    /// Binding evidence cannot decide the target (ambiguous or unread); carries its source line.
    Unread(usize),
    /// An authoritative result, including no project target.
    Answer(Option<ResolvedRef>),
}
