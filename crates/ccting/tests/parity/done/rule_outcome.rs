//! What one rule's verdict on one answer found. A type with no behaviour has no sibling test; render_verdicts' tests
//! prove how it is read.

/// PASS, FAIL or NOT RUN: a case that could not be scripted, or whose race did not happen, is neither PASS nor FAIL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleOutcome {
    /// The answer meets the rule.
    Pass,
    /// Why the product fails the rule, in plain words.
    Fail(String),
    /// Why the rule could not be judged: the case did not happen as scripted.
    NotRun(String),
}
