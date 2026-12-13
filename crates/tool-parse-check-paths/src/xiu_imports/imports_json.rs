//! `imports_json`: C2's answer for one file, as JSON.

use ::extract::xiu_reads::ImportStatement;
use serde_json::{json, Value};

/// C2's answer (server spec rule 63) for `file`, the index's repo-relative key: the `hash` of its disk bytes (null
/// with no `hash`, for a file not on disk), whether it is `stale`, and each of `imports` as `{line, text, names,
/// from}`, `from` as extract gives it (empty for a Rust statement with no path before its names, null for a Python
/// `import a, b`). With `not_indexed`, the words for a file Tessera does not index (rule 35) are added as
/// `not_indexed`.
pub fn imports_json(
    file: &str,
    hash: Option<&str>,
    stale: bool,
    not_indexed: Option<&str>,
    imports: &[ImportStatement],
) -> Value {
    let imports: Vec<Value> = imports
        .iter()
        .map(|statement| {
            json!({
                "line": statement.line,
                "text": statement.text,
                "names": statement.names,
                "from": statement.from,
            })
        })
        .collect();
    let mut value = json!({ "file": file, "hash": hash, "stale": stale });
    if let Some(words) = not_indexed {
        value["not_indexed"] = json!(words);
    }
    value["imports"] = json!(imports);
    value
}
