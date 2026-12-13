//! `blast_handler_args`: the `<program> blast` flags as `handle_blast`'s arguments (fork blast/extension.ts
//! `registerBlastCommand`, its `runBlast` call).

use super::blast_cli_args::BlastCliArgs;
use serde_json::{Map, Value};

/// `base`, `depth` and `format` as JSON strings when given, `strict: true` when the switch is; nothing else. The
/// path chose the project and the CLI has no session focus, so neither is passed.
pub fn blast_handler_args(args: &BlastCliArgs) -> Map<String, Value> {
    let mut map = Map::new();
    for (key, value) in [("base", &args.base), ("depth", &args.depth), ("format", &args.format)] {
        if let Some(value) = value {
            map.insert(key.to_string(), Value::String(value.clone()));
        }
    }
    if args.strict {
        map.insert("strict".to_string(), Value::Bool(true));
    }
    map
}
