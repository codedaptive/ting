//! `file_text`: a file's current text, read once per run.

use super::run_state::RunState;
use std::rc::Rc;
use regex::Regex;
use std::sync::LazyLock;
use tool_orphans_parse::{parse_rust, parse_swift, FileParse};

/// The current text of the file at `path`, read through the run's io once; `None` when it cannot be read.
pub fn file_text(st: &mut RunState<'_>, path: &str) -> Option<Rc<str>> {
    let io = st.io;
    st.texts.entry(path.to_string()).or_insert_with(|| io.source(path).map(Rc::from)).clone()
}

/// A line break, `\n` or `\r\n`, as the fork splits on.
static LINE_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\r?\n").unwrap_or_else(|err| panic!("invalid line-break pattern: {err}")));

/// The lines of the file at `path` (index 0 is line 1); `None` when it cannot be read.
pub fn file_lines(st: &mut RunState<'_>, path: &str) -> Option<Rc<[String]>> {
    if let Some(lines) = st.lines.get(path) {
        return lines.clone();
    }
    let lines: Option<Rc<[String]>> =
        file_text(st, path).map(|text| LINE_BREAK.split(&text).map(str::to_string).collect());
    st.lines.insert(path.to_string(), lines.clone());
    lines
}

/// The parse of the Rust or Swift file at `path`, one per file; `None` when `language` is neither or has no added
/// symbol in this run, the grammar cannot be set, the file cannot be read or the parse misses its budget. The callers'
/// fallback for `None`: the line walk for the attribute rules; for a Swift protocol or type path, no proof.
pub fn file_parse(st: &mut RunState<'_>, language: &str, path: &str) -> Option<Rc<FileParse>> {
    if !st.parsed_languages.iter().any(|parsed| parsed == language) {
        return None;
    }
    if let Some(parse) = st.parses.get(path) {
        return parse.clone();
    }
    let parse = file_text(st, path)
        .and_then(|text| if language == "rust" { parse_rust(&text) } else { parse_swift(&text) })
        .map(Rc::new);
    st.parses.insert(path.to_string(), parse.clone());
    parse
}
