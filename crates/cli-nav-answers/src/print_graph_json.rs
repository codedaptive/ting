//! Pretty CLI graph JSON with JavaScript's number spellings.

use cli_nav_support::js_number_text;
use serde_json::Value;
use std::io::{self, Write};

/// Serializes ordered JSON, formatting numbers as JavaScript rather than serde's float notation.
pub fn print_graph_json(value: &Value, out: &mut dyn Write) -> io::Result<()> {
    write_value(value, 0, out)?;
    writeln!(out)
}

fn write_value(value: &Value, depth: usize, out: &mut dyn Write) -> io::Result<()> {
    match value {
        Value::Number(number) => write!(
            out,
            "{}",
            number
                .as_f64()
                .map_or_else(|| "null".to_string(), js_number_text)
        ),
        Value::Array(items) => {
            write!(out, "[")?;
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    write!(out, ",")?;
                }
                write!(out, "\n{}", "  ".repeat(depth + 1))?;
                write_value(item, depth + 1, out)?;
            }
            if !items.is_empty() {
                write!(out, "\n{}", "  ".repeat(depth))?;
            }
            write!(out, "]")
        }
        Value::Object(items) => {
            write!(out, "{{")?;
            for (i, (key, item)) in items.iter().enumerate() {
                if i > 0 {
                    write!(out, ",")?;
                }
                write!(out, "\n{}", "  ".repeat(depth + 1))?;
                serde_json::to_writer(&mut *out, key)?;
                write!(out, ": ")?;
                write_value(item, depth + 1, out)?;
            }
            if !items.is_empty() {
                write!(out, "\n{}", "  ".repeat(depth))?;
            }
            write!(out, "}}")
        }
        _ => serde_json::to_writer(out, value).map_err(io::Error::other),
    }
}
