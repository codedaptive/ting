//! Reading JSON with comments (tsconfig, package.json, oh-package.json5, deno.json), keeping object order.

mod ordered_json;
mod ordered_json_deserialize;
mod read_jsonc_file;
mod strip_jsonc;
pub use ordered_json::OrderedJson;
pub use read_jsonc_file::read_jsonc_file;
pub use strip_jsonc::strip_jsonc;
