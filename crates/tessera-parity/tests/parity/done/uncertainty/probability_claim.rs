//! Finds where a text calls something a probability.
use crate::transcript_body::transcript_body;

/// The 1-based line of the first stdout line that speaks of a probability other than to deny it (rule 51: the
/// confidence number "is not a probability"): a line with the word `probability` or `probabilities` (any case) once
/// each `not a probability` is taken out. A word is a run of letters, digits and `_`, so an identifier such as
/// `probabilityOf` is not the word. Lines inside ``` fences are quoted source, not the tool's words, and are
/// skipped. None when there is no such line.
pub fn probability_claim(text: &str) -> Option<usize> {
    let mut fenced = false;
    for (at, line) in transcript_body(text).enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        let words = line.to_lowercase().replace("not a probability", "");
        let claims = words
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == "probability" || word == "probabilities");
        if !fenced && claims {
            return Some(at + 1);
        }
    }
    None
}
