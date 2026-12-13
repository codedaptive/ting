//! Parses site_classes.tsv.
use super::SiteClass;

/// The rows of `text`: four tab-separated fields `path needle class why`; lines starting `#` and blank lines are
/// skipped. A line with another field count is an Err naming its 1-based line number.
pub fn read_site_classes(text: &str) -> Result<Vec<SiteClass>, String> {
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            [path, needle, class, why] => rows.push(SiteClass {
                path: path.to_string(),
                needle: needle.to_string(),
                class: class.to_string(),
                why: why.to_string(),
            }),
            fields => {
                return Err(format!("line {}: {} tab-separated fields, want 4: {line}", index + 1, fields.len()))
            }
        }
    }
    Ok(rows)
}
