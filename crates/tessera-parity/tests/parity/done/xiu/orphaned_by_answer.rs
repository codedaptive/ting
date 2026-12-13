//! Done 11's `B3-answer`: what deleting src/other.rs::wrap leaves reached by nothing
//! (row B3 of the Xiu contract, which docs/MISSION-tessera-2026-10-30.md:120 places in part B).
use serde_json::{Map, Value};

use super::{case_json, XiuAnswers};

/// Rule 61's `orphaned` entry keys that the product writes as strings; it writes `start_line` and `end_line` as
/// numbers (crates/tool-orphans/src/handlers/orphaned_by/orphaned_by_read.rs:66-75).
const STRING_KEYS: [&str; 4] = ["id", "name", "kind", "file"];
const LINE_KEYS: [&str; 2] = ["start_line", "end_line"];

/// `b3` (symbols `[src/other.rs::wrap]`) answers in rule 61's shape (docs/SPEC-ting-server.md:328):
/// its top-level `orphaned` array holds an object whose `id` is `src/other.rs::helper` (wrap is its only caller) and
/// none whose `id` is `src/other.rs::wrap`. The helper entry is graded on all six keys rule 61 names for an entry:
/// `id`, `name`, `kind` and `file` as strings, `start_line` and `end_line` as whole numbers, the types the product
/// writes (rule 61 names the keys, not their types). `ids` is the echo of the input set and is not graded, nor is any other key; an `orphaned` entry that
/// is not an object does not count.
pub fn orphaned_by_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "b3")?;
    let entries: Vec<&Map<String, Value>> =
        answer.get("orphaned").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_object).collect();
    let with_id = |id: &str| entries.iter().copied().find(|entry| entry.get("id").and_then(Value::as_str) == Some(id));
    if with_id("src/other.rs::wrap").is_some() {
        return Err(format!("orphaned names the input wrap: {answer}"));
    }
    let helper = with_id("src/other.rs::helper").ok_or_else(|| format!("orphaned does not name helper: {answer}"))?;
    let missing: Vec<&str> = STRING_KEYS
        .into_iter()
        .filter(|key| !helper.get(*key).is_some_and(Value::is_string))
        .chain(LINE_KEYS.into_iter().filter(|key| !helper.get(*key).is_some_and(Value::is_u64)))
        .collect();
    if missing.is_empty() {
        Ok("src/other.rs::helper orphaned".into())
    } else {
        Err(format!("the helper entry lacks rule 61's {}: {answer}", missing.join(", ")))
    }
}
