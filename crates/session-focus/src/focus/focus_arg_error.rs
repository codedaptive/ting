//! A `--focus` value the server refuses.

/// A `--focus` value refused at launch: absolute, escaping the repository root after normalisation, or one
/// too many. The message names the bad value (or the count) and is shown to the user as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusArgError(pub String);
