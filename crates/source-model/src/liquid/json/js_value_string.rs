//! JavaScript String(rawVal) on the JSON arena; nested arrays join without recursion.
//! Rust String output replaces lone UTF-16 surrogates with U+FFFD.

use shared_text::js_number_string;
use source_data::JsonKind;
use source_data::JsonValue;

/// How deep nested arrays are joined. JavaScript joins deeper, until its stack runs out; past this depth an array
/// is written as empty, so a hostile text cannot overflow ours.
const MAX_ARRAY_DEPTH: usize = 256;

/// The value at `at` in `values` (`parse_json`'s list) as a template literal writes it: a string as itself (a lone
/// surrogate as U+FFFD), a number as `js_number_string` writes it, `true`, `false`, `null`, an object as
/// `[object Object]`, and an array as its elements joined with `,`, a `null` element as nothing.
pub fn js_value_string(values: &[JsonValue], at: usize) -> String {
    render_value(values, at, MAX_ARRAY_DEPTH)
}

pub(crate) fn render_value(values: &[JsonValue], value: usize, limit: usize) -> String {
    if matches!(values[value].kind, JsonKind::Null) {
        return "null".into();
    }
    let mut out = String::new();
    let mut stack = vec![Some((value, 0))];
    while let Some(next) = stack.pop() {
        let Some((index, depth)) = next else {
            out.push(',');
            continue;
        };
        match &values[index].kind {
            JsonKind::Array(items) if depth < limit => {
                for (position, &child) in items.iter().enumerate().rev() {
                    stack.push(Some((child, depth + 1)));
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
