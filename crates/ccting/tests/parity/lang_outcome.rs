//! What one language's run came to.

/// One language's result in a language-sample run (bin/lang-harness.sh). A skipped language is never counted as
/// passed: its sample or the sample folder was not there, so nothing was checked. `Display` ("PASSED",
/// "FAILED: <why>", "SKIPPED: <why>") is in lang_outcome_display.rs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LangOutcome {
    Passed,
    Failed(String),
    Skipped(String),
}
