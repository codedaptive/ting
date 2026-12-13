use crate::GrepError;

impl std::fmt::Display for GrepError {
    /// Port of grep-core.ts `GrepPatternError` and `GrepIndexError`'s unprefixed message.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pattern(message) | Self::Scope(message) | Self::Failed(message) => f.write_str(message),
        }
    }
}
