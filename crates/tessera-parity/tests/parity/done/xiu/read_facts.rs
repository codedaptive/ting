//! Reads done-11.sh's `facts.tsv`.
use std::collections::BTreeMap;

/// Each `key<TAB>value` line as a map entry; `#` lines and blank lines are skipped. The value is everything after
/// the first tab. A line with no tab is an error naming its 1-based line number.
pub fn read_facts(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut facts = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('\t')
            .ok_or_else(|| format!("facts.tsv line {}: no tab in {line:?}", index + 1))?;
        facts.insert(key.to_string(), value.to_string());
    }
    Ok(facts)
}
