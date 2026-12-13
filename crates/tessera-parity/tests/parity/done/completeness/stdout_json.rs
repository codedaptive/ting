//! The JSON object a JSON form of an answer prints.
use serde_json::Value;

use super::DoneAnswer;

/// The answer's stdout read as one JSON object; None when it is not one (a text form).
pub fn stdout_json(answer: &DoneAnswer) -> Option<Value> {
    serde_json::from_str::<Value>(&answer.stdout.join("\n"))
        .ok()
        .filter(Value::is_object)
}
