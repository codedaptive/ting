//! `render_inline_check_text`: `inline_check`'s JSON answer (server spec rule 64) as the lines
//! `<program> inline-check` prints.

use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::xiu_files_text::xiu_files_text;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list is `lookup_miss_text`'s lines. An `unsupported`
/// answer is its words, after `<id>` when it has one (spec rule 57: an unsupported language has none); a stale
/// target is `<id>`, `<file>` and `hash <hash>` (`none` when null), its file a `Stale:` line. Otherwise `<id>` then
/// the verdict (`verdict_text`), then `Call sites:` and `  <file>:<line>:<col>-<end_col>` per call site,
/// `  side effects` added when it has them and `  unverified` when its `verified` is false, or
/// `No call sites found in the index` in their place when there are none; then `xiu_files_text`'s block, whose stale
/// files are `Stale:` lines.
pub fn render_inline_check_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &xiu_state_lines(&stale, answer);
    }
    let (id, file) = (answer_word(answer, "id"), answer_word(answer, "file"));
    if let Some(words) = answer["unsupported"].as_str() {
        let id_line = if id.is_empty() { String::new() } else { format!("{id}\n") };
        return id_line + words + "\n" + &xiu_state_lines(&[], answer);
    }
    if answer["stale"] == true {
        let hash = answer["hash"].as_str().unwrap_or("none");
        return format!("{id}\n{file}\nhash {hash}\n") + &xiu_state_lines(&[file.to_string()], answer);
    }
    let mut text = format!("{id}\n{}", verdict_text(answer));
    let sites = answer["call_sites"].as_array().map_or(&[][..], Vec::as_slice);
    text += if sites.is_empty() { "No call sites found in the index\n" } else { "Call sites:\n" };
    for site in sites {
        let side_effects = if site["side_effects"] == true { "  side effects" } else { "" };
        let unverified = if site["verified"] == false { "  unverified" } else { "" };
        text += &format!(
            "  {}:{}:{}-{}{side_effects}{unverified}\n",
            answer_word(site, "file"),
            site["line"],
            site["col"],
            site["end_col"]
        );
    }
    let (files, stale) = xiu_files_text(answer);
    text + &files + &xiu_state_lines(&stale, answer)
}

/// `inlinable`, `body: <body>`, `params:` and `  <name>  <text>` per parameter (`(pattern)` for a null name) when
/// the answer is inlinable; else `not inlinable: <reason>`.
fn verdict_text(answer: &Value) -> String {
    if answer["inlinable"] != true {
        return format!("not inlinable: {}\n", answer_word(answer, "reason"));
    }
    let mut text = format!("inlinable\nbody: {}\nparams:\n", answer_word(answer, "body"));
    for param in answer["params"].as_array().into_iter().flatten() {
        let name = param["name"].as_str().unwrap_or("(pattern)");
        text += &format!("  {name}  {}\n", answer_word(param, "text"));
    }
    text
}
