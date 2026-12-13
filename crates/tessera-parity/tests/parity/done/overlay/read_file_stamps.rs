//! Reads the base db's file stamps (`EV/stamps-init.txt`, `EV/stamps-before.txt`, `EV/stamps-after.txt`).
use std::collections::BTreeMap;

/// Each line `path|indexed_at|content_hash` (sqlite3's default output) as path -> (indexed_at, content_hash). The
/// line is split on its last two '|', so a path may hold '|'; blank lines are skipped; a line with fewer than three
/// fields is an error naming the line.
pub fn read_file_stamps(text: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| match line.rsplitn(3, '|').collect::<Vec<_>>()[..] {
            [hash, indexed_at, path] => Ok((path.to_string(), (indexed_at.to_string(), hash.to_string()))),
            _ => Err(format!("line {}: not `path|indexed_at|content_hash`: {line:?}", index + 1)),
        })
        .collect()
}
