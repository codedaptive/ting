//! `MacroTruth`: the preprocessor walk's three-valued logic.

/// Truth that may depend on a build flag no file sets: `Some(true)`, `Some(false)`, or `None` for unknown (fork
/// `Truth` and its `and`, `or`, `not`, cpp-macro-visibility.ts:31, :57-61). A namespace for the three operators, since
/// `Option`'s own `and` and `or` mean something else.
pub(crate) struct MacroTruth;

impl MacroTruth {
    /// False when either is false, true when both are true, else unknown.
    pub(crate) fn and(a: Option<bool>, b: Option<bool>) -> Option<bool> {
        match (a, b) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        }
    }

    /// True when either is true, false when both are false, else unknown.
    pub(crate) fn or(a: Option<bool>, b: Option<bool>) -> Option<bool> {
        match (a, b) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        }
    }

    /// The negation; unknown stays unknown.
    pub(crate) fn not(a: Option<bool>) -> Option<bool> {
        a.map(|v| !v)
    }
}
