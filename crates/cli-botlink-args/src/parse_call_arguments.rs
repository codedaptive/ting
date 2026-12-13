//! The arguments of `botlink call`.

use serde_json::{Map, Value};

/// The tool arguments the tokens after `call <tool>` give, as one JSON object, or the usage error. As mootx01's
/// botLink: one JSON object is the base (positional, as `call <tool> '<json>'`, or `--args '<json>'`, so
/// nested objects and arrays pass), and `--key value` pairs overlay it, the pair winning on a shared key. A
/// pair's value is an integer when it parses as one, `true`/`false` a boolean, anything else a string (so
/// `--ratio 1.5` sends `"1.5"`; structured values go in the JSON object); a `--flag` with no value is `true`,
/// and a bare `--` is skipped. A base given twice, or one that is not a JSON object, is refused.
pub fn parse_call_arguments(tokens: &[String]) -> Result<Value, String> {
    let mut base: Option<Map<String, Value>> = None;
    let mut overlay = Map::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i].as_str();
        if token == "--args" {
            let raw = tokens
                .get(i + 1)
                .ok_or("'--args' needs a JSON object as its value")?;
            set_base(&mut base, raw)?;
            i += 2;
        } else if let Some(raw) = token.strip_prefix("--args=") {
            set_base(&mut base, raw)?;
            i += 1;
        } else if token == "--" {
            i += 1;
        } else if let Some(key) = token.strip_prefix("--") {
            match tokens.get(i + 1).filter(|next| !next.starts_with("--")) {
                Some(value) => {
                    overlay.insert(key.to_string(), decode(value));
                    i += 2;
                }
                None => {
                    overlay.insert(key.to_string(), Value::Bool(true));
                    i += 1;
                }
            }
        } else {
            set_base(&mut base, token)?;
            i += 1;
        }
    }
    let mut merged = base.unwrap_or_default();
    merged.extend(overlay);
    Ok(Value::Object(merged))
}

/// Sets the base object once: a second one is refused, as is a value that is not a JSON object.
fn set_base(base: &mut Option<Map<String, Value>>, raw: &str) -> Result<(), String> {
    if base.is_some() {
        return Err(
            "the call's arguments were given twice; give one JSON object (positional or --args) and \
             --key value pairs to overlay it"
                .to_string(),
        );
    }
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(map)) => {
            *base = Some(map);
            Ok(())
        }
        _ => Err(format!(
            "the call's arguments must be a JSON object, got '{raw}'"
        )),
    }
}

/// A `--key value` value: an integer, then a boolean, else the string as given.
fn decode(raw: &str) -> Value {
    if let Ok(n) = raw.parse::<i64>() {
        return Value::from(n);
    }
    match raw {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => Value::String(raw.to_string()),
    }
}
