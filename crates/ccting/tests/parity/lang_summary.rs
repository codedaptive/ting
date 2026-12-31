//! The summary line of a language-sample run.
use crate::lang_outcome::LangOutcome;

/// `lang-samples: <p> passed, <f> failed, <s> skipped (<n> languages)`: each outcome counted under its own kind,
/// so a run where every sample was missing reads "0 passed", never as a pass.
pub fn lang_summary(outcomes: &[LangOutcome]) -> String {
    let passed = outcomes
        .iter()
        .filter(|o| matches!(o, LangOutcome::Passed))
        .count();
    let failed = outcomes
        .iter()
        .filter(|o| matches!(o, LangOutcome::Failed(_)))
        .count();
    let skipped = outcomes
        .iter()
        .filter(|o| matches!(o, LangOutcome::Skipped(_)))
        .count();
    format!(
        "lang-samples: {passed} passed, {failed} failed, {skipped} skipped ({} languages)",
        outcomes.len()
    )
}
