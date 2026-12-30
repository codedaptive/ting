//! The entries of an MCP text answer, with the marks each carried.
use serde_json::Value;

use crate::mcp_text_entries::mcp_text_entries;
use crate::scorecard::ReturnedEntry;
use crate::scorecard::strip_marks;

/// The entries mcp_text_entries reads from the lines before the first line starting `--- `, each carrying the
/// server spec rule-49 marks of the line it was read from. The marks are stripped first: mcp_text_entries drops a
/// segment such as `L12 [name only]`, so a marked line would lose its entry. An entry whose `line` does not parse
/// as a u32 is left out. Line i's entries are those of lines 0..=i that lines 0..i do not already give, so an entry read
/// from a heading and the line after it carries the later line's marks.
pub fn text_returned_entries(text: &str) -> Vec<ReturnedEntry> {
    let lines: Vec<(String, Option<f64>, bool)> =
        text.lines().take_while(|line| !line.starts_with("--- ")).map(strip_marks).collect();
    let mut out = Vec::new();
    let mut before: Vec<Value> = Vec::new();
    for (i, (_, confidence, name_only)) in lines.iter().enumerate() {
        let prefix: Vec<&str> = lines[..=i].iter().map(|(line, _, _)| line.as_str()).collect();
        let now = mcp_text_entries(&prefix.join("\n"));
        let mut earlier = before;
        for value in &now {
            match earlier.iter().position(|e| e == value) {
                Some(at) => {
                    earlier.remove(at);
                }
                None => out.extend(returned(value, *confidence, *name_only)),
            }
        }
        before = now;
    }
    out
}

fn returned(value: &Value, confidence: Option<f64>, name_only: bool) -> Option<ReturnedEntry> {
    Some(ReturnedEntry {
        symbol: value["name"].as_str()?.into(),
        file: value["filePath"].as_str()?.into(),
        line: value["line"].as_str()?.parse().ok()?,
        confidence,
        name_only,
    })
}
