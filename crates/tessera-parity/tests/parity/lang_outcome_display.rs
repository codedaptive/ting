//! A language outcome as the run reports it.
use std::fmt;

use crate::lang_outcome::LangOutcome;

impl fmt::Display for LangOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LangOutcome::Passed => write!(f, "PASSED"),
            LangOutcome::Failed(why) => write!(f, "FAILED: {why}"),
            LangOutcome::Skipped(why) => write!(f, "SKIPPED: {why}"),
        }
    }
}
