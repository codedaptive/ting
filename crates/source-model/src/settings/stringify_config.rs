//! Two-space JSON.stringify on the arena: no recursive traversal or recursive drop at any nesting depth.

use shared_text::js_number_string;
use source_data::JsonKind;
use source_data::JsonValue;

use super::ordered_properties;
use super::quote_json_string::quote_json_string;

enum Task<'a> {
    Value(usize, usize),
    Key(&'a [u16]),
    Text(&'static str),
    Line(usize),
}

pub(super) fn stringify_config(values: &[JsonValue], root: usize) -> String {
    let mut out = String::new();
    let mut stack = vec![Task::Value(root, 0)];
    while let Some(task) = stack.pop() {
        match task {
            Task::Text(text) => out.push_str(text),
            Task::Key(key) => out.push_str(&quote_json_string(key)),
            Task::Line(depth) => {
                out.push('\n');
                out.push_str(&"  ".repeat(depth));
            }
            Task::Value(index, depth) => write_value(&values[index].kind, depth, &mut out, &mut stack),
        }
    }
    out.push('\n');
    out
}

fn write_value<'a>(kind: &'a JsonKind, depth: usize, out: &mut String, stack: &mut Vec<Task<'a>>) {
    match kind {
        JsonKind::Object(properties) => schedule_object(properties, depth, out, stack),
        JsonKind::Array(items) => schedule_array(items, depth, out, stack),
        JsonKind::String(units) => out.push_str(&quote_json_string(units)),
        JsonKind::Number(text) => {
            // JSON.parse rounds to binary64; JSON.stringify writes non-finite numbers as null.
            let number = text.parse::<f64>().unwrap_or(f64::NAN);
            out.push_str(&if number.is_finite() {
                js_number_string(number)
            } else {
                "null".into()
            });
        }
        JsonKind::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        JsonKind::Null => out.push_str("null"),
    }
}

fn schedule_object<'a>(properties: &'a [(Vec<u16>, usize)], depth: usize, out: &mut String, stack: &mut Vec<Task<'a>>) {
    out.push('{');
    stack.push(Task::Text("}"));
    if !properties.is_empty() {
        stack.push(Task::Line(depth));
    }
    for (position, (key, child)) in ordered_properties(properties).into_iter().enumerate().rev() {
        stack.push(Task::Value(child, depth + 1));
        stack.push(Task::Text(": "));
        stack.push(Task::Key(key));
        stack.push(Task::Line(depth + 1));
        if position > 0 {
            stack.push(Task::Text(","));
        }
    }
}

fn schedule_array(items: &[usize], depth: usize, out: &mut String, stack: &mut Vec<Task<'_>>) {
    out.push('[');
    stack.push(Task::Text("]"));
    if !items.is_empty() {
        stack.push(Task::Line(depth));
    }
    for (position, &child) in items.iter().enumerate().rev() {
        stack.push(Task::Value(child, depth + 1));
        stack.push(Task::Line(depth + 1));
        if position > 0 {
            stack.push(Task::Text(","));
        }
    }
}
