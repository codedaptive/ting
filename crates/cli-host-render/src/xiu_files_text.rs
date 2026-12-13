//! `xiu_files_text`: a Xiu answer's `files` list (server spec rule 57) as text lines.

use super::answer_word::answer_word;
use serde_json::Value;

/// `Files:` then `  <file>  hash <hash>` per entry of `answer["files"]` in the answer's order, `hash none` when the
/// hash is null, each line ending "\n"; ("", []) when `files` is absent or empty. The Vec holds the file of each
/// entry marked `stale: true`, in order, for the `Stale:` lines.
pub(super) fn xiu_files_text(answer: &Value) -> (String, Vec<String>) {
    let files = answer["files"].as_array().map_or(&[][..], Vec::as_slice);
    if files.is_empty() {
        return (String::new(), Vec::new());
    }
    let mut text = String::from("Files:\n");
    let mut stale = Vec::new();
    for entry in files {
        let file = answer_word(entry, "file");
        text += &format!("  {file}  hash {}\n", entry["hash"].as_str().unwrap_or("none"));
        if entry["stale"] == true {
            stale.push(file.to_string());
        }
    }
    (text, stale)
}
