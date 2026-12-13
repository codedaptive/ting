//! `CompletenessReason`: one reason an answer may be missing edges, with its words.

use crate::ReasonKind;

/// One reason that applies to an answer: its kind and the plain words naming what it applies to
/// (SPEC-codegraph-server rule 45). `reason_details` builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletenessReason {
    pub kind: ReasonKind,
    pub detail: String,
}
