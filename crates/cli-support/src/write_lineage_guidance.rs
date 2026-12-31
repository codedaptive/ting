use serde_json::json;
use std::io::Write;

pub fn write_lineage_guidance(guidance: &str, json: bool, out: &mut dyn Write) -> std::io::Result<i32> {
    if json {
        writeln!(out, "{}", json!({"message": guidance}))?;
    } else {
        writeln!(out, "{guidance}")?;
    }
    Ok(1)
}
