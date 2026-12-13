//! `read_files_args`: read `files`'s arguments as the fork does.

use serde_json::{Map, Value};

use ::tool_support::handlers::js_number;

use super::files_args::FilesArgs;
use super::files_format::FilesFormat;

/// The arguments of one call, read with the fork's JavaScript coercions: a `path` or `pattern` that is not a
/// non-empty string counts as absent (the server refused any non-string one already, as the fork's `execute` does);
/// `format` is `flat` or `grouped` when it says so and `tree` otherwise; `includeMetadata` is off only for `false`;
/// `maxDepth`, unless absent or null, is read as JavaScript's `Number()` reads it (`js_number`) and clamped to 1..=20
/// (`f64::clamp` keeps NaN, as `Math.max(1, Math.min(20, NaN))` does).
pub fn read_files_args(args: &Map<String, Value>) -> FilesArgs {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let format = match args.get("format").and_then(Value::as_str) {
        Some("flat") => FilesFormat::Flat,
        Some("grouped") => FilesFormat::Grouped,
        _ => FilesFormat::Tree,
    };
    let max_depth = match args.get("maxDepth") {
        None | Some(Value::Null) => None,
        Some(value) => Some(js_number(value).clamp(1.0, 20.0)),
    };
    FilesArgs {
        path: text("path"),
        pattern: text("pattern"),
        format,
        include_metadata: args.get("includeMetadata") != Some(&Value::Bool(false)),
        max_depth,
    }
}
