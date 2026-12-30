//! The verdict on an answered language whose status judge passed.
use crate::lang_outcome::LangOutcome;

/// Passed only when there are no `problems` and no `unchecked` correct facts. Any unchecked fact fails the
/// language with "correctness not checked" (until a language's correct rows are all checked, the language
/// is failed); problems are counted in the reason, and the two reasons are joined with "; " when both apply.
pub fn answered_verdict(problems: usize, unchecked: usize) -> LangOutcome {
    match (problems, unchecked) {
        (0, 0) => LangOutcome::Passed,
        (0, _) => LangOutcome::Failed("correctness not checked".into()),
        (p, 0) => LangOutcome::Failed(format!("{p} problems (listed above)")),
        (p, _) => LangOutcome::Failed(format!("{p} problems (listed above); correctness not checked")),
    }
}
