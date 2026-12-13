//! The two shapes the orphans report prints (fork render.ts): text for a reader and JSON for a tool. Both list
//! entries in the order `find_orphans` sorted them. A guessed entry's evidence is capped per kind: JSON carries at
//! most `JSON_EVIDENCE_CAP` of each, text prints at most `TEXT_EVIDENCE_CAP` of each and then `+N more`.

mod js_number_value;
mod json_evidence_cap;
mod json_report;
mod text_evidence_cap;
mod text_report;
use js_number_value::js_number_value;
pub use json_evidence_cap::JSON_EVIDENCE_CAP;
pub use json_report::json_report;
pub use text_evidence_cap::TEXT_EVIDENCE_CAP;
pub use text_report::text_report;
