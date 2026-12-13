//! The call's final diagnostic report, with attribution from the delivered text. `finish` returns it and writes
//! nothing; `explore_parts` writes it (`emit`) once, for the read it answers from.
use crate::ExploreDiagnostics;
use serde_json::Value;
impl ExploreDiagnostics {
    pub fn finish(&self, text: &str, allocated_chars: usize, hard_ceiling: usize, files_included: usize) -> Value {
        self.build_report(text, allocated_chars, hard_ceiling, files_included)
    }
}
