//! The parts of a Python assignment statement.

/// A statement split at its top-level assignment operators (fork `pythonAssignment`'s result, name-matcher.ts:608):
/// `a = b = 1` has targets `"a "` and `" b "` and value `" 1"`, each text as written, spaces kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonAssignmentParts {
    /// The text before each top-level `=`, an augmented operator (`+=`) cut off its end.
    pub targets: Vec<String>,
    /// The text after the last top-level `=`.
    pub value: String,
    /// Whether any of the operators is augmented (`+=`, `//=`, `**=`, …).
    pub augmented: bool,
}
