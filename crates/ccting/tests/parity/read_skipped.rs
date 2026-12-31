//! Keep unsupported queries distinct from empty answers.
use std::collections::BTreeMap;
use crate::answer_key::AnswerKey;

pub fn read_skipped(text: &str) -> Result<BTreeMap<AnswerKey, String>, String> {
    let mut rows = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') { continue; }
        let fields: Vec<_> = line.splitn(3, '\t').collect();
        if fields.len() != 3 {
            return Err(format!("line {}: expected tool, query and reason", i + 1));
        }
        rows.insert(AnswerKey::new(fields[0], fields[1]), fields[2].to_string());
    }
    Ok(rows)
}
