//! The CLI args of one queries.tsv row (the columns after tool and id), so the tests send what the harness sends.
use std::fs;
use std::path::Path;

pub fn query_row(tool: &str, id: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/queries.tsv");
    let text = fs::read_to_string(path).unwrap();
    let cols: Vec<&str> = text
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|cols| cols.len() >= 2 && cols[0] == tool && cols[1] == id)
        .unwrap_or_else(|| panic!("queries.tsv has no row {tool}/{id}"));
    cols[2..].iter().map(|s| s.to_string()).collect()
}
