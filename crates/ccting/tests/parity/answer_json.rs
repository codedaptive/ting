//! The JSON in an answer file.
use serde_json::Value;

/// The JSON document an answer holds, or `None` when it holds none. An answer is the CLI's stdout, then
/// `--- stderr ---` and `--- exit <code> ---` lines (bin/lib.sh's capture); only the stdout part is parsed. The
/// normaliser writes `<N>` for a volatile number (README "What is normalised", rule 4), which is not JSON, so each
/// `<N>` reads as 0 here: no check compares a normalised number.
pub fn answer_json(text: &str) -> Option<Value> {
    let stdout: Vec<&str> = text
        .lines()
        .take_while(|line| !line.starts_with("--- "))
        .collect();
    serde_json::from_str(&stdout.join("\n").replace("<N>", "0")).ok()
}
