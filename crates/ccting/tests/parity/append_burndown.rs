//! Append a run's row to the current table, or keep an older or absent table untouched and start a new one.
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;

const HEADER_LINE: &str =
    "| date | commit | matched | judged | reported | status | files | search | callers | callees | impact | node | unresolved |";
const SEPARATOR_LINE: &str = "|---|---|---|---|---|---|---|---|---|---|---|---|---|";

pub fn append_burndown(path: &Path, row: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).read(true).append(true).open(path)?;
    let mut existing = String::new();
    file.read_to_string(&mut existing)?;
    let header = format!("{HEADER_LINE}\n{SEPARATOR_LINE}\n");
    if existing.is_empty() {
        return file.write_all(format!("{header}{row}").as_bytes());
    }
    if existing.lines().rev().find(|line| line.starts_with("| date |")) == Some(HEADER_LINE) {
        return file.write_all(row.as_bytes());
    }
    let newline = if existing.ends_with('\n') { "" } else { "\n" };
    file.write_all(format!("{newline}\n{header}{row}").as_bytes())
}
