//! `read_blast_args`: a blast call's inputs, each type-checked as the fork's handler checks it.

use super::BlastArgs;
use serde_json::{Map, Value};

/// The call's inputs, each type-checked as the fork's handler (blast/extension.ts `blastTool.handle`) checks it; a JSON
/// null is absent. A wrong type answers its guidance text. `focus` is left `None`: it needs the project, so the
/// handler sets it.
pub(super) fn read_blast_args(args: &Map<String, Value>) -> Result<BlastArgs, &'static str> {
    let present = |key: &str| args.get(key).filter(|value| !value.is_null());
    let base = match present("base") {
        None => None,
        Some(Value::String(base)) => Some(base.clone()),
        Some(_) => return Err("✗ base must be a git ref given as a string, e.g. \"origin/main\"."),
    };
    let depth = match present("depth") {
        Some(depth) if !depth.is_string() && !depth.is_number() => {
            return Err("✗ depth must be a positive number or \"all\".")
        }
        depth => depth.cloned(),
    };
    let format = match present("format") {
        None => None,
        Some(Value::String(format)) => Some(format.clone()),
        Some(_) => return Err("✗ format must be text, markdown or json."),
    };
    let strict = match present("strict") {
        None => false,
        Some(Value::Bool(strict)) => *strict,
        Some(_) => return Err("✗ strict must be true or false."),
    };
    Ok(BlastArgs { base, depth, format, strict, focus: None })
}
