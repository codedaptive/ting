//! `read_orphans_args`: an orphans call's inputs, each checked as the fork's handler checks it.

use super::OrphansArgs;
use serde_json::{Map, Value};
use tool_support::handlers::format_refusal;

/// The fork's `orphansTool.handle` checks (orphans/extension.ts), in its order; a JSON null is absent. A missing or
/// empty `base` answers the required guidance, a non-string one the git-ref guidance, a non-string `format` the
/// format guidance. `projectPath` is checked by the tool's admission, not here; a string `format` is kept as given
/// for `run_orphans` to check.
pub fn read_orphans_args(args: &Map<String, Value>) -> Result<OrphansArgs, String> {
    let present = |key: &str| args.get(key).filter(|value| !value.is_null());
    let base = match present("base") {
        None => return Err(BASE_REQUIRED.into()),
        Some(Value::String(base)) if base.is_empty() => return Err(BASE_REQUIRED.into()),
        Some(Value::String(base)) => base.clone(),
        Some(_) => return Err("✗ base must be a git ref given as a string, e.g. \"origin/main\".".into()),
    };
    let format = match present("format") {
        None => None,
        Some(Value::String(format)) => Some(format.clone()),
        Some(_) => return Err(format_refusal(None)),
    };
    Ok(OrphansArgs { base: Some(base), format })
}

const BASE_REQUIRED: &str = concat!(
    "✗ base is required: the git ref to compare against, e.g. \"origin/main\". Orphans lists the ",
    "symbols added since the merge base of base and HEAD."
);
