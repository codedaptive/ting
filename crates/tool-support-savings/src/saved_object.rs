//! `saved_object`: the numbers of one tokens-saved estimate, as the JSON `saved` object.

use serde_json::{json, Value};

/// The `saved` object of server spec rule 26 for `files` credited files of `baseline_chars` characters and an answer of
/// `output_chars` characters (rule 24): tokens are characters / 4 rounded half up, so `(chars + 2) / 4`; B and X are
/// the baseline's and the answer's tokens; N = B − X, never below 0; P = N × 100 / B rounded down, 0 when B is 0.
/// The keys keep the spec's order (serde_json is built with `preserve_order`).
pub(crate) fn saved_object(files: usize, baseline_chars: usize, output_chars: usize) -> Value {
    let baseline_tokens = (baseline_chars + 2) / 4;
    let output_tokens = (output_chars + 2) / 4;
    let tokens_saved = baseline_tokens.saturating_sub(output_tokens);
    json!({
        "files": files,
        "baseline_chars": baseline_chars,
        "output_chars": output_chars,
        "baseline_tokens": baseline_tokens,
        "output_tokens": output_tokens,
        "tokens_saved": tokens_saved,
        "percent": (tokens_saved * 100).checked_div(baseline_tokens).unwrap_or(0),
    })
}
