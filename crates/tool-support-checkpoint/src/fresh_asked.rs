//! `fresh_asked`: whether a call asked for the fresh wait.

use serde_json::{Map, Value};

/// Only `"fresh": true` asks; any other value or type does not, as the fork's `args.fresh === true`.
pub fn fresh_asked(args: &Map<String, Value>) -> bool {
    args.get("fresh") == Some(&Value::Bool(true))
}
