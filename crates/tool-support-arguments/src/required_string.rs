//! `required_string`: a required text argument, checked as the fork checks it.

use serde_json::{Map, Value};

use search::search::js_length;
use server_core::protocol::ToolResult;

use crate::error_result::error_result;

/// The longest required text argument, in UTF-16 units (the fork's `MAX_INPUT_LENGTH`): a bound on what one call
/// can make the search read, against clients that send megabyte queries.
const MAX_INPUT_LENGTH: usize = 10_000;

/// The fork's `validateString(args[name], name)`: the argument when it is a non-empty string of at most
/// `MAX_INPUT_LENGTH` UTF-16 units, as given (not trimmed); otherwise the fork's error answer.
pub fn required_string<'a>(args: &'a Map<String, Value>, name: &str) -> Result<&'a str, ToolResult> {
    match args.get(name) {
        Some(Value::String(value)) if !value.is_empty() => {
            let length = js_length(value);
            if length > MAX_INPUT_LENGTH {
                Err(error_result(&format!(
                    "{name} exceeds maximum length of {MAX_INPUT_LENGTH} characters (got {length})"
                )))
            } else {
                Ok(value)
            }
        }
        _ => Err(error_result(&format!("{name} must be a non-empty string"))),
    }
}
