//! `suspects_json_text`: the JSON report as text, as the fork prints it.

use super::{suspects_to_json, Suspect};

/// `JSON.stringify(report, null, 2)`: two-space indentation, `": "` after keys, no trailing newline; serde_json's
/// alternate `Display` writes exactly that.
pub fn suspects_json_text(suspects: &[Suspect]) -> String {
    format!("{:#}", suspects_to_json(suspects))
}
