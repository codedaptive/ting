//! Matches one answer's returned entries against its expected rows.
use crate::scorecard::EntryMatch;
use crate::scorecard::EntryTally;
use crate::scorecard::LabelRow;
use crate::scorecard::ReturnedEntry;

/// Matches on (symbol, file); the line is a second check only. Rows whose symbol is `-` add nothing. Rows and
/// entries are each deduplicated by (symbol, file), the first kept (MCP text lists one entry per call-site line).
/// `found` counts the rows some entry matches and `right` the entries some row matches; `line_differs` pairs each
/// found row that names a line with its entry when the lines differ, and the tally's `line_differs` counts those
/// pairs. Every list is in input order.
pub fn match_entries(expected: &[LabelRow], returned: &[ReturnedEntry]) -> EntryMatch {
    let rows = dedup(expected.iter().filter(|row| row.symbol != "-"), row_key);
    let entries = dedup(returned.iter(), entry_key);
    let mut out = EntryMatch::default();
    for row in &rows {
        match entries.iter().find(|entry| entry_key(entry) == row_key(row)) {
            Some(entry) if row.line.is_some_and(|line| line != entry.line) => {
                out.line_differs.push(((*row).clone(), (*entry).clone()));
            }
            Some(_) => {}
            None => out.missed.push((*row).clone()),
        }
    }
    for entry in &entries {
        let list = if rows.iter().any(|row| row_key(row) == entry_key(entry)) { &mut out.right } else { &mut out.wrong };
        list.push((*entry).clone());
    }
    out.tally = EntryTally {
        expected: rows.len(),
        found: rows.len() - out.missed.len(),
        returned: entries.len(),
        right: out.right.len(),
        line_differs: out.line_differs.len(),
    };
    out
}

fn row_key(row: &LabelRow) -> (&str, &str) {
    (&row.symbol, &row.file)
}

fn entry_key(entry: &ReturnedEntry) -> (&str, &str) {
    (&entry.symbol, &entry.file)
}

/// The items of `items` whose key no earlier item has.
fn dedup<'a, T>(items: impl Iterator<Item = &'a T>, key: fn(&T) -> (&str, &str)) -> Vec<&'a T> {
    let mut out: Vec<&T> = Vec::new();
    for item in items {
        if !out.iter().any(|kept| key(kept) == key(item)) {
            out.push(item);
        }
    }
    out
}
