//! `refuse_path_argument`: the fork's check of a path-shaped argument.

use serde_json::{Map, Value};

use server_core::protocol::ToolResult;
use tool_support_arguments::error_result;

/// The longest path-shaped argument, in UTF-16 units (the fork's `MAX_PATH_LENGTH`).
const MAX_PATH_LENGTH: usize = 4_096;

/// The fork's `validateOptionalPath` for the argument `name` (`path` or `pattern`), which its `execute` runs on
/// every call: absent or null passes; anything but a string, or a string longer than `MAX_PATH_LENGTH`, is refused
/// with the fork's error answer.
pub fn refuse_path_argument(args: &Map<String, Value>, name: &str) -> Option<ToolResult> {
    match args.get(name) {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) => {
            let length = value.encode_utf16().count();
            (length > MAX_PATH_LENGTH).then(|| {
                error_result(&format!(
                    "{name} exceeds maximum length of {MAX_PATH_LENGTH} characters (got {length})"
                ))
            })
        }
        Some(_) => Some(error_result(&format!("{name} must be a string"))),
    }
}
