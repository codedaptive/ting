//! `lookup_miss_text`: the lines of a Xiu lookup that found no single symbol (server spec rule 57).

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use serde_json::Value;

/// None when `answer["candidates"]` is not an array. An empty one is the `not_found` words and "\n"; a non-empty one
/// is `Several symbols match; ask again with an id:` then `  <id>  <kind>  <file>:<start_line>-<end_line>` per
/// candidate, the place left out without both lines, each line ending "\n". The Vec holds the file of each
/// candidate marked `stale: true`, in order, for the `Stale:` lines.
pub(super) fn lookup_miss_text(answer: &Value) -> Option<(String, Vec<String>)> {
    let candidates = answer["candidates"].as_array()?;
    if candidates.is_empty() {
        return Some((format!("{}\n", answer_word(answer, "not_found")), Vec::new()));
    }
    let mut text = String::from("Several symbols match; ask again with an id:\n");
    let mut stale = Vec::new();
    for candidate in candidates {
        let file = answer_word(candidate, "file");
        let place =
            answer_span(candidate, "start_line", "end_line").map_or(String::new(), |lines| format!("  {file}:{lines}"));
        text += &format!("  {}  {}{place}\n", answer_word(candidate, "id"), answer_word(candidate, "kind"));
        if candidate["stale"] == true {
            stale.push(file.to_string());
        }
    }
    Some((text, stale))
}
