//! One Done 15 case's answers and facts, as its script wrote them. A type with no behaviour has no sibling test; the
//! case judges' tests build it by hand.
use std::collections::BTreeMap;

/// The case's folder `case/<case>/`: each `<step>.txt` answer (raw, capture form) by step, and facts.tsv's
/// key-value lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CaseFiles {
    /// The case's name, as its folder and its answer ids (`case/<case>/<step>`) give it.
    pub case: String,
    pub steps: BTreeMap<String, String>,
    pub facts: BTreeMap<String, String>,
}
