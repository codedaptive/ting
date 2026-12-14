//! `count_tokens_saved`: one answer's tokens-saved estimate, credited and recorded in its session.

use std::path::Path;

use ::tool_protocol::SavingsSession;

use crate::read_baseline_files::read_baseline_files;
use crate::saved_line::saved_line;
use crate::saved_object::saved_object;
use crate::TokensSaved;

/// The tokens-saved estimate of one answer of `verb` (the tool or command name), answered from the project at `root`
/// (server spec rules 24-28).
///
/// Call it once per answer: each call credits the files and records the estimate. A caller that prints the line puts
/// it first, joined to the answer by a newline.
///
/// `files` are the index-relative paths of the files that hold the answer's symbols, in the answer's rank order;
/// repeats are allowed. `output` is the answer as delivered (after any cut), without the line (rule 24's X): for a
/// text answer every content item's text, for a JSON answer the object without `saved`.
///
/// With `savings` `None` it reads no file, credits and records nothing, and gives no line and a `saved` object of
/// zeros. With a session it reads the first 8 distinct `files` under `root` from disk (a file that cannot be read is
/// left out), offers each (path, SHA-256 hex of its bytes) to `SavingsSession::credit` in that order, and takes the
/// files it newly credits as the baseline: B is their characters / 4 rounded half up, X is `output`'s, characters
/// being Unicode scalar values. It then calls `SavingsSession::record(root, verb, X, B)` once, whatever the switch
/// and B 0 included.
///
/// `line` is `[ccting] saved ≈ N tokens (estimate)` when `SavingsSession::line_on` and B is at least 1, else
/// `None`; it is given whether or not the caller's answer is JSON, and a JSON caller ignores it (no line goes inside
/// JSON output). `saved` is rule 26's object, for a JSON answer to carry.
pub fn count_tokens_saved(
    sources: Option<&dyn source_api::SourceRead>,
    root: &Path,
    files: &[String],
    output: &str,
    verb: &str,
    savings: Option<&dyn SavingsSession>,
) -> TokensSaved {
    let Some(savings) = savings else {
        return TokensSaved { line: None, saved: saved_object(0, 0, 0) };
    };
    let read = read_baseline_files(sources, root, files);
    let offered: Vec<(String, String)> = read.iter().map(|(path, hash, _)| (path.clone(), hash.clone())).collect();
    let credited = savings.credit(&offered);
    let (count, baseline_chars) = read
        .iter()
        .filter(|(path, ..)| credited.contains(path))
        .fold((0, 0), |(count, sum), (.., chars)| (count + 1, sum + chars));
    let saved = saved_object(count, baseline_chars, output.chars().count());
    let tokens = |key: &str| saved[key].as_u64().unwrap_or(0);
    savings.record(root, verb, tokens("output_tokens"), tokens("baseline_tokens"));
    let line = (savings.line_on() && tokens("baseline_tokens") >= 1).then(|| saved_line(tokens("tokens_saved")));
    TokensSaved { line, saved }
}
