//! An answer-set folder's skip list.
use std::collections::BTreeMap;
use std::path::Path;

use crate::answer_key::AnswerKey;
use crate::read_skipped::read_skipped;

/// The rows of `<dir>/skipped.tsv` (read_skipped); an absent file is an empty list. An unreadable or malformed
/// file is an error naming its path.
pub fn skipped_from(dir: &Path) -> Result<BTreeMap<AnswerKey, String>, String> {
    let path = dir.join("skipped.tsv");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    read_skipped(&text).map_err(|e| format!("{}: {e}", path.display()))
}
