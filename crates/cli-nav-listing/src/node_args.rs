//! The CLI's node-mode selection and tool argument mapping.

use cli_nav_support::{js_parse_int, NavArgs};
use serde_json::{Map, Value};

/// Builds the handler's arguments without reproducing its symbol or file lookup.
pub fn node_args(options: &NavArgs) -> Map<String, Value> {
    let mut args = Map::new();
    let name = options.positionals.first().filter(|name| !name.is_empty());
    match options
        .options
        .get("--file")
        .filter(|file| !file.is_empty())
    {
        Some(file) => {
            args.insert("file".to_string(), Value::String(file.clone()));
            if let Some(name) = name.filter(|name| *name != file) {
                args.insert("symbol".to_string(), Value::String(name.clone()));
                args.insert("includeCode".to_string(), Value::Bool(true));
            }
        }
        None => {
            if let Some(name) = name {
                if name.contains(['/', '\\']) {
                    args.insert("file".to_string(), Value::String(name.replace('\\', "/")));
                } else {
                    args.insert("symbol".to_string(), Value::String(name.clone()));
                    args.insert("includeCode".to_string(), Value::Bool(true));
                }
            }
        }
    }
    if let Some(value) = options
        .options
        .get("--limit")
        .filter(|value| !value.is_empty())
    {
        let number = js_parse_int(value);
        if number > 0.0 {
            // The handler saturates a positive limit to usize::MAX; f64::MAX keeps
            // that result for Infinity, which JSON cannot carry.
            args.insert("limit".to_string(), Value::from(number.min(f64::MAX)));
        }
    }
    if options.options.contains_key("--symbols-only") {
        args.insert("symbolsOnly".to_string(), Value::Bool(true));
    }
    args
}

/// Keeps a nonempty offset as a JavaScript number, including NaN and Infinity.
pub fn node_offset(options: &NavArgs) -> Option<f64> {
    options
        .options
        .get("--offset")
        .filter(|value| !value.is_empty())
        .map(|value| js_parse_int(value))
}
