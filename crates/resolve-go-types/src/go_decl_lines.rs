//! `go_decl_lines`: a Go type declaration's lines, comments dropped.

use std::sync::LazyLock;

use regex::Regex;
use shared_model::Node;

/// A `/* … */` comment closed on its line.
static BLOCK_COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"/\*.*?\*/").ok());

/// The lines of `lines` from `node`'s start line to its end line, each with its `//` comment and then its
/// one-line `/* … */` comments removed; with `from_column`, the first line starts at the node's start column, where
/// a type's name is (fork `src/resolution/name-matcher.ts:25962-25966, 26008-26011`). Empty for a file that cannot
/// be read.
pub(crate) fn go_decl_lines(node: &Node, lines: Option<&Vec<String>>, from_column: bool) -> Vec<String> {
    let Some(lines) = lines else { return Vec::new() };
    let start = node.start_line.saturating_sub(1) as usize;
    let end = (node.end_line as usize).min(lines.len());
    let column = if from_column { node.start_column as usize } else { 0 };
    lines
        .get(start..end.max(start))
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let line = if i == 0 { line.get(column..).unwrap_or_default() } else { line.as_str() };
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            match BLOCK_COMMENT.as_ref() {
                Some(re) => re.replace_all(code, "").into_owned(),
                None => code.to_string(),
            }
        })
        .collect()
}
