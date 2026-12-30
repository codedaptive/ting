//! The steps a scenario transcript reports as not run.
use crate::transcript_body::transcript_body;

/// Each bare `not run: <reason>` line in the body of `side` (transcript_body), with the `== <step>` header it sits
/// under (empty before any header).
pub fn steps_not_run(side: &str) -> Vec<(String, String)> {
    let mut step = "";
    let mut skipped = Vec::new();
    for line in transcript_body(side) {
        if let Some(header) = line.strip_prefix("== ") {
            step = header;
        } else if let Some(reason) = line.strip_prefix("not run: ") {
            skipped.push((step.to_string(), reason.to_string()));
        }
    }
    skipped
}
