//! An empty gather still produces a diagnostic report, noting `reason`. `finish_empty`
//! returns it and writes nothing; `explore_parts` writes it (`emit`) once, for the read it answers from.
use crate::ExploreDiagnostics;
use serde_json::Value;
impl ExploreDiagnostics {
    pub fn finish_empty(&mut self, reason: &str) -> Value {
        self.note = Some(reason.into());
        self.build_report("", 0, 0, 0)
    }
}
