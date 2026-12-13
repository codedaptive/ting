//! `orphans_tool_args`: the parsed `<program> orphans` options as `orphans`' arguments (fork
//! orphans/extension.ts:57).

use super::orphans_cli_args::OrphansCliArgs;
use serde_json::{Map, Value};

/// `base` as given (an empty string included; absent when `--base` was not given) and `format`: `json` with
/// `--json`, else `text`. `--path` chooses the index, so it is not an argument.
pub fn orphans_tool_args(args: &OrphansCliArgs) -> Map<String, Value> {
    let mut map = Map::new();
    if let Some(base) = &args.base {
        map.insert("base".to_string(), Value::String(base.clone()));
    }
    let format = if args.json { "json" } else { "text" };
    map.insert("format".to_string(), Value::String(format.to_string()));
    map
}
