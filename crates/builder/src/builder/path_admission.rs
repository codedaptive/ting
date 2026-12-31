use super::RefusalReason;
use ::index::ScopeVerdict;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathAdmission {
    Admitted(String),
    Refused(RefusalReason),
    Undecided(ScopeVerdict),
}
