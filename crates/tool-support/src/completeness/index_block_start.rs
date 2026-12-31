use std::iter::{self, Peekable};

pub fn index_block_start(text: &str) -> Option<usize> {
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
