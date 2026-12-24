use ::server_core::protocol::{ToolContent, ToolResult};
use std::iter::{self, Peekable};

use super::PARTIAL_INDEX_SIGN;

pub fn place_partial_index_sign(mut result: ToolResult, partial: bool) -> ToolResult {
    if !partial || result.is_error {
        return result;
    }
    let start = result
        .content
        .first()
        .filter(|item| item.kind == "text")
        .and_then(|item| index_block_start(&item.text));
    match start {
        Some(start) => {
            let item = &mut result.content[0];
            let (before, block) = item.text.split_at(start);
            let sep = if before.is_empty() || before.ends_with("\n\n") {
                ""
            } else {
                "\n"
            };
            item.text = format!("{before}{sep}{PARTIAL_INDEX_SIGN}\n\n{block}");
        }
        None => result.content.push(ToolContent {
            kind: "text".to_string(),
            text: PARTIAL_INDEX_SIGN.to_string(),
        }),
    }
    result
}

fn index_block_start(text: &str) -> Option<usize> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut lines = body.split('\n').rev().peekable();
    let index = take_lines(&mut lines, usize::MAX, is_index_line);
    if index == 0 {
        return None;
    }
    let folder = take_lines(&mut lines, 1, |line| line.starts_with("Folder: "));
    let stale = take_lines(&mut lines, usize::MAX, |line| line.starts_with("Stale: "));
    Some(body.len() + 1 - index - folder - stale)
}

fn take_lines<'a, I: Iterator<Item = &'a str>>(
    lines: &mut Peekable<I>,
    limit: usize,
    matches: impl Fn(&str) -> bool,
) -> usize {
    iter::from_fn(|| lines.next_if(|&line| matches(line)))
        .take(limit)
        .map(|line| line.len() + 1)
        .sum()
}

fn is_index_line(line: &str) -> bool {
    line.strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(_, write)| {
            !write.is_empty() && write.bytes().all(|b| b.is_ascii_digit())
        })
}
