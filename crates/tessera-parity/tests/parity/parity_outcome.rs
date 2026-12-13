//! Preserve answers beside their classifications for reports and tallies.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;

/// A comparison's result. `differences` are the judged failures (a core answer that differs in its entries,
/// shows none where an answer did not say none, or is missing), each with its unresolved tag; they and any correctness
/// failure fail a run. `known` are excused by a known-differences row (ADR 0001), `better` by a correctness fact
/// Tessera's answer shows and the fork's does not, and `reported` are shown but not judged (not a core answer, or the
/// same core entries in other wording), each with its reason.
pub struct ParityOutcome {
    pub left: AnswerSet,
    pub right: AnswerSet,
    pub differences: Vec<(Difference, Option<&'static str>)>,
    pub known: Vec<(Difference, String)>,
    pub better: Vec<(Difference, String)>,
    pub reported: Vec<(Difference, String)>,
    /// Keys whose left answer came from the fork's CLI goldens (`cli_reference`), in key order.
    pub cli: Vec<AnswerKey>,
    pub skipped: Vec<(AnswerKey, String)>,
}
