//! A framework pass's best answer and whether ordinary strategies may run.

use ::resolve_base::types::ResolvedRef;

pub struct FrameworkAttempt {
    pub best: Option<ResolvedRef>,
    pub finished: bool,
}
