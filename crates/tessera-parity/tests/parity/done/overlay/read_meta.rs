//! Reads the base db's project metadata (`EV/base-meta-after.txt`).
use std::collections::BTreeMap;

/// Each line `key|value` (sqlite3's default output) as key -> value, split on the first '|' since a value may hold
/// '|'. A line with no '|' (a blank line) is skipped.
pub fn read_meta(text: &str) -> BTreeMap<String, String> {
    text.lines().filter_map(|line| line.split_once('|')).map(|(key, value)| (key.into(), value.into())).collect()
}
