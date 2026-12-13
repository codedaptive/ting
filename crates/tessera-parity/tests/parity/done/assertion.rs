//! One judged assertion of a Done check.

/// One assertion of a Done check, judged PASS or FAIL from the evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assertion {
    /// The assertion's id within its check, like "6a1".
    pub id: String,
    /// Whether the assertion holds.
    pub pass: bool,
    /// What the judgement read and found, one line.
    pub evidence: String,
    /// The lane that owns the behaviour (the lanes of rules/product.md); printed only on a FAIL.
    pub owner: String,
    /// The file:line where that behaviour starts; printed only on a FAIL.
    pub site: String,
}
