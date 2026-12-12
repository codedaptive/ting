use ::server_core::savings::SavingsSession;
use ::tool_support::tokens_saved::count_tokens_saved;
use serde_json::Value;
use std::path::Path;

pub(crate) fn with_cli_tokens_saved(
    answer: Vec<u8>,
    json: bool,
    root: &Path,
    files: &[String],
    verb: &str,
    savings: Option<&dyn SavingsSession>,
) -> Vec<u8> {
    let output = String::from_utf8_lossy(&answer);
    let counted = if json { output.strip_suffix('\n').unwrap_or(&output) } else { &output };
    let estimate = count_tokens_saved(root, files, counted, verb, savings);
    if !json {
        return match estimate.line {
            Some(line) => [line.as_bytes(), b"\n", &answer].concat(),
            None => answer,
        };
    }
    let Ok(Value::Object(object)) = serde_json::from_slice(&answer) else {
        return answer;
    };
    let Some((body, suffix)) = output.rsplit_once('}') else {
        return answer;
    };
    let comma = if object.is_empty() { "" } else { "," };
    let saved = format!("{:#}", estimate.saved).replace('\n', "\n  ");
    format!("{}{comma}\n  \"saved\": {saved}\n}}{suffix}", body.trim_end()).into_bytes()
}
