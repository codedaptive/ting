//! `module_config_digest`: a digest of what resolution reads from one tsconfig or jsconfig.

use super::sha256_prefix::sha256_prefix;
use resolve_base_jsonc::{strip_jsonc, OrderedJson};

/// Writes `value` as `JSON.stringify` does: compact, object keys in file order, and a number in its shortest form, so
/// an integral one has no `.0` (Rust's `f64` display matches JS for the values a config holds; it differs for `-0`
/// and where JS switches to exponent form, from 1e21 and below 1e-6). Unlike JS, array-index keys (canonical integers
/// below 2^32 - 1, such as "10" or "2") keep file order too; `JSON.stringify` writes them first, in ascending order.
fn write_js_json(value: &OrderedJson, out: &mut String) {
    match value {
        OrderedJson::Null => out.push_str("null"),
        OrderedJson::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        OrderedJson::Number(number) => out.push_str(&number.to_string()),
        OrderedJson::String(text) => {
            out.push_str(&serde_json::Value::from(text.as_str()).to_string())
        }
        OrderedJson::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_js_json(item, out);
            }
            out.push(']');
        }
        OrderedJson::Object(entries) => {
            out.push('{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::Value::from(key.as_str()).to_string());
                out.push(':');
                write_js_json(item, out);
            }
            out.push('}');
        }
    }
}

/// The text the digest covers: `[extends, compilerOptions.baseUrl, compilerOptions.paths]` as JS JSON (but
/// array-index object keys keep file order, see `write_js_json`), each missing one `null` (fork 4fdda779
/// src/resolution/path-aliases.ts:252-257). As the fork's `readTsconfigLike` (path-aliases.ts:235-244), any parsed
/// object or array is a config (an array has none of the fields); text that does not parse, or parses to a scalar, is
/// no config and covers `""`.
fn alias_config_fields(text: &str) -> String {
    let raw = match serde_json::from_str(&strip_jsonc(text)) {
        Ok(raw @ (OrderedJson::Object(_) | OrderedJson::Array(_))) => raw,
        _ => return String::new(),
    };
    let options = raw.get("compilerOptions");
    let fields = [
        raw.get("extends"),
        options.and_then(|o| o.get("baseUrl")),
        options.and_then(|o| o.get("paths")),
    ];
    let array = fields.map(|field| field.cloned().unwrap_or(OrderedJson::Null));
    let mut out = String::new();
    write_js_json(&OrderedJson::Array(array.to_vec()), &mut out);
    out
}

/// The first 16 lowercase hex digits of the SHA-256 of what resolution reads from the config `text`: its `extends`,
/// `baseUrl` and `paths` (fork 4fdda779 src/resolution/index.ts:309-320), not its bytes, so a `strict` flag, a comment
/// or whitespace moves nothing.
pub fn module_config_digest(text: &str) -> String {
    sha256_prefix(&alias_config_fields(text))
}
