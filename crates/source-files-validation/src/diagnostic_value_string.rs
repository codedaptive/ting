//! JavaScript String(rawVal) on the JSON arena; nested arrays join without recursion.
//! Rust String output replaces lone UTF-16 surrogates with U+FFFD.

use source_files_liquid::json::JsonKind;
use source_files_liquid::json::JsonValue;
use ::shared::js_number_string;

pub(super) fn diagnostic_value_string(values: &[JsonValue], value: usize) -> String {
    if matches!(values[value].kind, JsonKind::Null) {
        return "null".into();
    }
    let mut out = String::new();
    let mut stack = vec![Some(value)];
    while let Some(next) = stack.pop() {
        let Some(index) = next else {
            out.push(',');
            continue;
        };
        match &values[index].kind {
            JsonKind::Array(items) => {
                for (position, &child) in items.iter().enumerate().rev() {
                    stack.push(Some(child));
                    if position > 0 {
                        stack.push(None);
                    }
                }
            }
            kind => append_scalar(kind, &mut out),
        }
    }
    out
}

fn append_scalar(kind: &JsonKind, out: &mut String) {
    match kind {
        JsonKind::String(units) => out.push_str(&String::from_utf16_lossy(units)),
        JsonKind::Number(text) => out.push_str(&js_number_string(text.parse::<f64>().unwrap_or(f64::NAN))),
        JsonKind::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        JsonKind::Object(_) => out.push_str("[object Object]"),
        _ => {}
    }
}
