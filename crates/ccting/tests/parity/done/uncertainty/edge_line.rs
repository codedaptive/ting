//! One edge as an explore text answer shows it. A type with no behaviour has no sibling test; explore_edge_lines'
//! tests prove how one is read.

/// An edge line of explore's text: a Relationships line `- <source> → <target>[ marks]`, or a Flow step's arrow
/// `   ↓ <kind>[ (when ...)][ marks]` between two numbered steps.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeLine {
    /// The 1-based line of the raw answer.
    pub line: usize,
    /// True for a Flow arrow, false for a Relationships line.
    pub flow: bool,
    /// The edge kind: the Relationships group (`calls`, `references`, ...) or the arrow's first word.
    pub kind: String,
    /// The source symbol's name.
    pub source: String,
    /// The target symbol's name, its marks taken off.
    pub target: String,
    /// The whole line as the answer prints it.
    pub text: String,
}
